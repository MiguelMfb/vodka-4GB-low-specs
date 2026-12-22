# Video aportado por el usuario: resultados y límites

Grabación de 115,436 s, 1280 × 720 a 60 imágenes/s de captura. Esa frecuencia del archivo no es el rendimiento del juego. SHA-256 del original: `40d76d7c419c98cd2ed3a5b13ddbf0d03c17b9f60b94f86ae5c1eb450ac299f7`. No se publica el video completo ni la ruta privada del usuario.

El usuario identifica una edición personalizada con **FG activado** y confirma el equipo: **MSI Thin 15 B13UC, Intel Core i5-13420H, NVIDIA RTX 3050 Laptop de 4 GB y 16 GB de RAM**. La identificación del equipo procede del propietario, no de inferir el modelo a partir del presupuesto de memoria. El overlay identifica **VODKA 0.9.0-rc.4**, DLSS 2x, resolución interna 736 × 416 y salida 1280 × 720. Es evidencia de esa sesión anterior, no de la nueva build LOW SPECS 0.9 ni una comparativa contra 0.9.0 normal. El TGP y driver no quedan establecidos.

**Configuración de la prueba confirmada por el propietario:** escalado en modo **Equilibrado**; **iluminación, texturas, sombras y el resto de ajustes gráficos en Medio**. Frame Generation estaba **activado**. Estas condiciones acompañan a los resultados publicados; no se atribuyen a ajustes altos o ultra ni a FG desactivado.

## Capturas seleccionadas

Solo el contador de FPS, recorte 210 × 38 desde (20, 40). Extracción con FFmpeg, WebP sin pérdida, sin alterar cifras. Se revisó una muestra por segundo para elegir momentos altos y se verificaron estos instantes en el video original. No se afirma un máximo absoluto entre todas las imágenes.

| Tiempo | Mostrados, con FG | Reales indicados por el overlay |
| --- | ---: | ---: |
| 00:29,004 | 37 | 19 |
| 00:30,000 | 36 | 18 |

![37 FPS mostrados, 19 reales](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/performance-clip/29s.webp)
![36 FPS mostrados, 18 reales](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/performance-clip/30s.webp)

Son **picos seleccionados**, no promedios. Los 59 FPS del menú de pausa, visibles cerca del final, se excluyen. La aplicación carga estos dos recortes únicamente al abrir su apartado y libera sus fuentes al cerrarlo.

## Contexto observado

| Tiempo aproximado | Lectura visible |
| --- | --- |
| 12,5 s | 27 mostrados / 13 reales; 75,2 ms reales |
| 25 s | 32 / 16; 63,5 ms reales |
| 29 s | 37 / 19; 53,6 ms; aviso VRAM llena, 4,7 GB contabilizados frente a presupuesto 3,3 GB |
| 37,5 s | 35 / 18; 56,1 ms; RAM 4,6 GB; compartida 1,0 de 7,2 GB; presupuesto Windows 3,3 GB; GPU 89%; CPU 45% |
| 50 s | 33 / 17; 60,5 ms; RAM 4,5 GB; GPU 95%; CPU 51%; Reflex Frame Warp muestra actividad |
| 62,5 s | 33 / 17; 59,9 ms |
| 87,5 s | Conducción: 29 / 14; 69,6 ms |
| 100 s | Conducción: 26 / 13; 76,4 ms |
| 112,5 s | Menú de pausa: 59; excluido de rendimiento de juego |

En el overlay expandido el uso VRAM aparece frente a un límite interno de 2,8 GB y se informa aparte el presupuesto Windows de 3,3 GB. La memoria compartida no equivale a VRAM física adicional. A los 37,5 s: 1% low móvil 5 FPS, 0,1% low 2 FPS y peor frame del último minuto 573,1 ms; a los 62,5 s esos indicadores son 10, 6 y 155 ms. No son percentiles calculados por nosotros para todo el clip y el peor frame no es el p99.

Se observan exteriores diurnos, desplazamiento a pie y conducción. No se verifican noche, lluvia, interiores, tráfico intenso controlado ni una sesión prolongada. El video no permite establecer estabilidad de larga duración, calidad sin regresiones, ganancia porcentual A/B ni **30 FPS reales sostenidos sin FG**. Esas mediciones siguen pendientes; no se inventa una estimación de mejora.

## Procedencia del código

- [VODKA 0.9.0, skuza-oss](https://github.com/skuza-oss/vodka/commit/e71f45ab581e2a6e4562e3dd4413ee72a29add5b): base completa; ascendencia LarpCity/larp conservada.
- [Tequila 0.5.2, recompdev](https://github.com/recompdev/tequila/commit/109f766b574ed70a5b62734f1cc83845d7c7177a): adaptaciones selectivas, también partes compatibles de 0.5.1. [Auditoría por commit](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/docs/MSI-TEQUILA-AUDIT.md), con cambios diferidos explícitos.
- MiguelMfb: personalización, perfiles, interfaz española y políticas adaptativas. [Licencias y bibliotecas](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/ATTRIBUTION.md).

Los tests automáticos del código se detallan en VALIDACION y no se atribuyen al video. El análisis visual y los recortes no requieren abrir el lanzador nativo ni el juego.
