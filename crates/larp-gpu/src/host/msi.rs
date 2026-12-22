//! Optional MSI V2 sampler. Timing counters overlap. Zero budget means unavailable.
use std::sync::mpsc::{sync_channel, SyncSender};
use std::io::{BufWriter, Write};
use std::time::{SystemTime, UNIX_EPOCH};

const FIELDS: &str = "frame,time_us,dt_us,present_us,gpu_wait_us,prep_us,pso_wait_us,copy_bytes,draws,budget_bytes,used_bytes,system_budget_bytes,thin_us,residency_us,pressure,card_copies,barriers,utc_us,discarded,dlssfg_us,frame_wait_us,heapfeed_us,pre_prep_us";
type Row = [u64; 23];

#[derive(Default)]
pub(super) struct Sampler {
    frames: u64,
    elapsed: u64,
    next: u64,
    every: bool,
    tx: Option<SyncSender<Row>>,
    lost: u64,
    anchor: u64,
}

fn utc_us() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_micros() as u64
}

fn start() -> Option<SyncSender<Row>> {
    let path = if let Some(dir) = std::env::var_os("MSI_CAPTURE_DIR") {
        std::path::PathBuf::from(dir).join(format!("frames-{}-{}.csv",std::process::id(),utc_us()))
    } else {
        std::path::PathBuf::from(std::env::var_os("MSI_FRAME_CSV")?)
    };
    let (tx,rx) = sync_channel::<Row>(1024);
    std::thread::Builder::new().name("msi-csv".into()).spawn(move || {
        let write = || -> std::io::Result<()> {
            let mut file = BufWriter::new(std::fs::File::create_new(&path)?);
            writeln!(file, "{FIELDS}")?;
            let mut flush_at = 0;
            for row in rx {
                for (i,value) in row.iter().enumerate() {
                    if i != 0 { file.write_all(b",")?; }
                    write!(file, "{value}")?;
                }
                writeln!(file)?;
                if row[1] >= flush_at {
                    file.flush()?;
                    flush_at = row[1] + 250_000;
                }
            }
            file.flush()
        };
        if let Err(err) = write() { tracing::warn!(%err, "MSI: captura no disponible"); }
    }).ok()?;
    Some(tx)
}

impl Sampler {
    pub(super) fn record(&mut self, dt: u32, h: &[u64;12], bytes: u64, draws: u64, copies: u64, barriers: u64) {
        self.elapsed += u64::from(dt);
        self.frames += 1;
        if self.frames == 1 {
            self.every = std::env::var_os("LARP_HITCH_MS").is_some();
            self.tx = start();
            if self.tx.is_some() { self.anchor = utc_us().saturating_sub(self.elapsed); }
        }
        let Some(tx) = &self.tx else { return };
        let (budget,used,system) = crate::cardmem::msi_cached_figures().map_or((0,0,0), |m| (m.budget,m.used,m.system));
        let row = [self.frames,self.elapsed,u64::from(dt),h[super::HITCH_PRESENT],
            h[super::HITCH_GPU_WAIT],h[super::HITCH_PREP],h[super::HITCH_PSO_WAIT],bytes,draws,budget,used,system,
            h[super::HITCH_THIN_WAIT],h[super::HITCH_RESIDENCY],u64::from(crate::cardmem::pressure_level()),
            copies,barriers,self.anchor+self.elapsed,self.lost,h[super::HITCH_DLSSFG],h[super::HITCH_FRAME_WAIT],
            h[super::HITCH_HEAPFEED],h[super::HITCH_PRE_PREP]];
        match tx.try_send(row) {
            Ok(()) => {}
            Err(std::sync::mpsc::TrySendError::Full(_)) => self.lost += 1,
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => self.tx = None,
        }
    }

    pub(super) fn should_log(&mut self, dt: u32) -> bool {
        if self.every || dt >= 150_000 { return true; }
        if self.elapsed < self.next { return false; }
        self.next = self.elapsed + 1_000_000;
        true
    }
}

#[test]
fn preserves_stalls_and_diagnostics() {
    let mut s = Sampler::default();
    assert!(s.should_log(70_000));
    assert!(!s.should_log(70_000));
    assert!(s.should_log(160_000));
    s.elapsed = 1_000_000;
    assert!(s.should_log(70_000));
    s.every = true;
    assert!(s.should_log(70_000));
}

#[test]
fn msi_queue_pressure_does_not_block() {
    let (tx,rx) = sync_channel(1);
    let mut s = Sampler { frames:1, tx: Some(tx), ..Default::default() };
    let mut h = [0;12];
    h[super::HITCH_THIN_WAIT] = 421;
    h[super::HITCH_DLSSFG] = 321;
    s.record(15000,&h,7,11,2,3);
    s.record(17000,&h,9,14,3,4);
    let row = rx.try_recv().unwrap();
    assert_eq!(row.len(),FIELDS.split(',').count());
    assert_eq!(row[12],421);
    assert_eq!(row[19],321);
    assert_eq!(row[15],2);
    assert_eq!(row[16],3);
    s.record(18000,&h,0,0,0,0);
    let last = rx.try_recv().unwrap();
    assert_eq!((last[0],last[1],last[18]),(4,50000,1));
    drop(rx);
    s.record(11000,&h,0,0,0,0);
    assert!(s.tx.is_none());
}
