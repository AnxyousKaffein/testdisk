# ¿Modelo de IA? Evaluación honesta (antes de usar ninguno)

Orden exigido: optimizar conversión y recuperación SIN IA primero, y solo
después evaluar un modelo. Eso es lo que se ha hecho:

1. **Sin IA ya se llega a 9/9 exactos** en el banco sintético (JPEG/PNG/MP4
   contiguos y fragmentados, incluido moov-al-final), frente a 3/9 del C
   original. La señal que faltaba no era estadística: era *decodificar* la
   estructura (entropía JPEG, CRC PNG, cadena NAL H.264, cadena de átomos).
2. **Dónde ayudaría un modelo, y dónde no**:
   - No en JPEG/PNG/MP4 con estructura intacta: la validación formal
     (decodificar/C RC/cadena) es exacta y más rápida que inferir.
   - Sí podría ayudar en formatos sin validador barato (p.ej. cámaras RAW
     propietarios, vídeo de códecs exóticos) o cuando el inicio del archivo
     está dañado y no hay cabecera que validar. Ahí un clasificador de
     continuación (¿este cluster sigue a este prefijo?) entrenado con
     imágenes sintéticas fragmentadas (como las de este banco) podría
     puntuar candidatos donde hoy todos empatan a 0.
   - Coste: dataset etiquetado por familia, inferencia por candidato
     (miles por ruptura) — incompatible con la velocidad actual salvo como
     desempate de último recurso.
3. **Conclusión**: no se usa modelo en esta entrega. Si se aborda, que sea
   como *fallback* acotado tras agotar la validación estructural, nunca
   como sustituto. Entrenarlo exigiría generar un corpus fragmentado por
   familia (el generador de este proyecto ya lo hace para JPG/PNG/MP4).
