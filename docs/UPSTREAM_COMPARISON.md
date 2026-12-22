# Comparación de VODKA LOW SPECS y Beddie 2.0

Referencia donante: `29333c13af363c0f88dd4cb9842a3fbac313a861`; base inicial local: `1554bdcbaac2a6b82b7beaae52aec86bc9c7696f`. [Auditoría detallada de funciones, commits, procedencia y riesgos](BEDDIE_TECHNICAL_AUDIT.md).

## Conclusión

Nuestra base completa es VODKA 0.9.0 con adaptaciones MSI/Tequila; Beddie 2.0 sigue partiendo de 0.7.6. Varias novedades del donante son backports de rutas que ya tenemos. No reemplazar el motor por Beddie ni aplicar sus defaults de 6/8 GB a la RTX 3050 de 4 GB. No hay benchmark A/B que demuestre una ganancia del donante en nuestro equipo.

| Comportamiento | Estado relativo | Tratamiento para el candidato |
| --- | --- | --- |
| Pacing VODKA 0.9.0 | Ya presente | Conservar un único controlador, FG/Reflex y waitable timer. |
| Warm-up NVIDIA con guardas de RAM | Ya presente y evolucionado | Mantener nuestra versión y correcciones de cooldown/presión. |
| Desactivar listas diferidas | Política distinta, no corrección universal | Experimento explícito con `LARP_DEFER_LISTS=0`, solo proceso hijo; conservar defaults. |
| Cuatro traductores en 4P+4E | Donante cambia dimensionamiento | Diferir defaults; medir primero topología y esperas. |
| Slow-first/E cores/prioridad elevada | Opt-ins/otras rutas | No cambiar afinidad, QoS ni prioridad automáticamente. |
| Límite de 6.000 drawn PSO | Nuevo frente a snapshot local | Diferir por residencia, stutter y persistencia de historial; no borrar/reescribir caché. |
| Prioridades residency generales | Parcial solapamiento con mecanismos distintos | No duplicar SetResidencyPriority; conservar guardas de committed/placed. |
| Reserva DXGI | No existe la ruta donante | Diferir hasta verificar procedencia y medir presupuesto real bajo competencia. |
| Buffer-ahead / heap-ahead | Mecanismo adicional | Diferir; necesita revisar todo productor/consumidor de lifetime/copia. |
| UI half | Rendering diferente | Diferir para preservar calidad y evitar cambios sin prueba visual. |
| Diagnóstico longitudinal CPU | Idea útil, módulo no presente | Herramienta independiente de solo lectura; fuentes y campos no disponibles explícitos. |
| Coach basado en métricas | Nueva presentación, heurísticas sin calibrar aquí | Interpretar métricas disponibles; ninguna autoaplicación de settings. |
| Perfiles del donante | Usan objetivos y FG diferentes | No sustituir perfiles existentes ni habilitar FG para demostrar FPS reales. |
| Actualizador con destino Beddie | No corresponde a nuestro producto | Mantener actualizaciones manuales y verificación propia. |
| Exclusiones Defender | No permitido por el encargo | Rechazar; no desactivar protección ni añadir exclusiones. |
| Hooks para bloquear overlays/spinfix/insertq | Fuera de la mejora de diagnóstico; requieren evaluación amplia | Diferir; sin ejecutar parches donantes en título ni tocar protecciones. |

## Preservación

Una optimización puede dejar iguales HLSL y formatos persistentes y aun así disparar recreación de PSO del driver, alterar residencia o degradar calidad. La condición del usuario exige proteger cachés y sus ajustes; por eso este candidato no adopta caps de retención, targets reducidos ni traductores nuevos como defaults sin medición.

Las herramientas independientes pueden empaquetarse junto a los ejecutables existentes, sin sustituir los binarios de rendering ni escribir en datos/cachés. Si el coordinador modifica runtime, debe documentar por separado los inputs de cache afectados, comparar manifests y verificar exactamente qué cambió antes de publicar.

## Qué falta probar

Prueba A/B controlada en MSI Thin 15 B13UC/i5-13420H/RTX 3050 Laptop 4 GB/16 GB, con misma resolución, perfil, driver, energía y caché caliente. FG desactivado para FPS reales. Escenas de conducción, tráfico, interiores, noche y lluvia, más sesiones prolongadas. Registrar promedio, tails, memoria y revisión visual separada. El video histórico RC4 FG-ON no sirve como control numérico de este candidato.

Todos los números de rendimiento atribuidos a otros proyectos permanecen como referencias no reproducidas. Esta comparación no declara una ganancia de FPS, ausencia de regresiones ni compatibilidad universal del juego.
