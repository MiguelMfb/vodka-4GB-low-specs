# VODKA LOW SPECS 0.9 — 4 GB / 6 GB VRAM optimized targets

VODKA LOW SPECS 0.9 es un motor comunitario para Windows x64 / Rust / DirectX 12, con políticas de memoria y streaming orientadas a recursos limitados. “Optimized targets” describe el objetivo del proyecto, no una certificación ni un benchmark. El mínimo de VRAM recomendado por upstream es 8 GB: 4 y 6 GB son experimentales. Ningún modelo de esta página está certificado por una partida completa de esta edición. No se garantiza 30 FPS ni la compatibilidad por tener una cantidad de memoria concreta.

## GPU portátiles candidatas

| GPU dedicada de portátil | VRAM de referencia | Estado |
| --- | --- | --- |
| NVIDIA GeForce RTX 3050 Laptop GPU | 4 GB o 6 GB según variante | Objetivo principal; comprobar SKU y driver |
| NVIDIA GeForce RTX 3050 Ti Laptop GPU | 4 GB | Candidata, sin partida validada |
| NVIDIA GeForce RTX 3060 Laptop GPU | 6 GB | Candidata, sin partida validada |
| NVIDIA GeForce RTX 4050 Laptop GPU | 6 GB | Candidata, sin partida validada |

No confundir versiones Laptop/Mobile/Max-Q con tarjetas de escritorio del mismo nombre. El TGP, MUX/Optimus, refrigeración, driver y resolución cambian el resultado. La compatibilidad requiere las funciones Direct3D 12 específicas que comprueba el motor, no solo “DirectX 12” en la ficha.

Fuentes de memoria/variantes: [NVIDIA RTX 30 Laptop](https://www.nvidia.com/en-us/geforce/laptops/30-series/) y [NVIDIA RTX 40 Laptop](https://www.nvidia.com/en-eu/geforce/laptops/compare/). Estas especificaciones del fabricante no son pruebas de VODKA.

## Equipos de ejemplo para evaluar

| Equipo/configuración de referencia | Qué verificar |
| --- | --- |
| MSI Thin 15 B13UC-1000US: i5-13420H, RTX 3050 Laptop 4 GB, 16 GB DDR4 | Objetivo solicitado; sin benchmark del juego |
| Lenovo IdeaPad Gaming 3 15ACH6 con RTX 3050 Ti 4 GB o RTX 3060 6 GB | SKU, RAM instalada, TGP y funciones D3D12 |
| Lenovo LOQ 15ARP10E con RTX 3050 6 GB o RTX 4050 6 GB | SKU exacto y configuración de RAM |
| Lenovo LOQ 16IRH8 con RTX 3050 6 GB o RTX 4050 6 GB | SKU exacto y configuración de RAM |
| Acer Nitro V 15 ANV15-51 con RTX 4050 6 GB | SKU exacto y configuración de RAM |

Fuentes: [MSI](https://us-store.msi.com/Laptops/Gaming-Series/Thin-15-B13UC-1000US?limit=48), [IdeaPad PSREF](https://psref.lenovo.com/Product/IdeaPad/IdeaPad_Gaming_3_15ACH6), [LOQ 15 PSREF](https://psref.lenovo.com/Product/LOQ/LOQ_15ARP10E), [LOQ 16 PSREF](https://psref.lenovo.com/Product/LOQ/LOQ_16IRH8), [Acer](https://store.acer.com/en-gb/acer-nitro-v-15-gaming-laptop-anv15-51-black-nh-qnbek-009). Una familia de portátiles puede tener variantes que no cumplen estos requisitos.

## CPU y RAM: ejemplos de configuraciones, no lista de compatibilidad

La build Windows requiere x86-64-v3/AVX2. Referencias del proyecto: Intel Core i5-13420H como objetivo, AMD Ryzen 5 7535HS como equipo de compilación. Compilar en un CPU no verifica FPS en él.

Otros ejemplos para evaluar con GPU dedicada compatible: Core i5-11400H, i5-12450H, i5-12500H, i5-13500H; Core i7-11800H, i7-12650H, i7-12700H, i7-13620H; Ryzen 5 5600H, 6600H, 7535HS, 7640HS; Ryzen 7 5800H, 6800H, 7735HS, 7840HS. No son recomendaciones de compra ni resultados medidos. El CPU no compensa una GPU sin las funciones requeridas.

RAM de referencia: **16 GB**. Configuraciones de 24, 32, 48 y 64 GB o más pueden ofrecer margen de memoria física/commit, pero no hay una curva de rendimiento medida. DDR4 y DDR5 dependen del equipo; no son intercambiables. Más RAM o memoria GPU compartida no convierten una tarjeta de 4 GB en una de 6/8 GB. Mantén suficiente espacio libre en SSD y el archivo de paginación administrado por Windows.

## Modelos que no se anuncian como compatibles

No se certifican GTX 1050/1050 Ti/1650/1650 Ti/1660 Ti, GTX 1060, series MX, Intel UHD/Iris Xe ni Radeon integradas por tener 4/6 GB o memoria compartida. La falta de prueba y las funciones D3D12 requeridas impiden prometer funcionamiento. Tampoco se certifican Radeon RX 6500M/6550M de 4 GB o RX 6600M/7600S de 8 GB sin la validación de driver y rendering correspondiente; AMD continúa experimental en upstream.

## Cómo aportar una prueba útil

Incluye modelo completo, VRAM dedicada, TGP, CPU, RAM, driver, versión de Windows, build ID, resolución, perfil y FG OFF. Mide escenas reales, 1% low/p99 y estabilidad; adjunta comprobación visual separada. No uses FPS del menú ni frames generados como evidencia. No publiques archivos del juego ni cachés privadas.

Prueba histórica de juego, equipo confirmado por el propietario: MSI Thin 15 B13UC, Intel Core i5-13420H, RTX 3050 Laptop 4 GB y 16 GB RAM. Edición personalizada RC4 con FG activado; escalado Equilibrado e iluminación, texturas, sombras y resto de ajustes gráficos en Medio, según confirmación del propietario. Muestras seleccionadas de 37/19 y 36/18 FPS mostrados/reales. No es una validación de la nueva build ni una comparación A/B.
