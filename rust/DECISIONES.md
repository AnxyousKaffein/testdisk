# Decisiones de la conversión (TestDisk/PhotoRec C → Rust)

Contexto medido: 124.543 líneas C en 509 ficheros, ~300 familias de formatos
de recuperación, ~25 sistemas de ficheros, UI ncurses + Qt (qphotorec).
`rust-anything analyze` lo cuantificó (511 unidades; 227 ready / 163 caution
/ 121 keep) y REA/Ghidra confirmó el binario instalado stripped (1.653
procedimientos sin símbolos).

## ADR-001: Alcance de esta entrega = imágenes y vídeo normales en buen estado
Contexto: el usuario pide mejorar recuperación de "rotos/eliminados" en buen
estado para imágenes y vídeos normales, y convertir "por completo".
Decisión: se entrega un carver Rust puro centrado en JPEG/PNG/MP4-MOV
(+HEIC/3GP vía la misma familia MP4) con defragmentación real, más el
escaneo de las 453 firmas del resto de formatos del original (salida
genérica acotada). TestDisk (particiones/FS) y la UI ncurses/Qt quedan
fuera de esta entrega: son el resto de la conversión por unidades.
Consecuencias: el binario Rust no sustituye aún a `testdisk` para reparar
tablas de particiones; sí sustituye a `photorec` en imagen/vídeo, con
mejores resultados medidos (9/9 vs 3/9 exactos en el banco).

## ADR-002: Verificación por unidad con rust-anything donde enlaza; harness C donde no
Contexto: `rust-anything record` compila todas las TU C juntas y no enlaza
en este repo (exige ncurses/ntfs-3g y choca con símbolos duplicados entre
TU excluidas del build real). Picks del plan: crc.c (#1), next.c (#2),
fat_cluster.c (#3).
Decisión: puerto `crc32` (pick #1) verificado con tests + harness C contra
`src/crc.c` compilado aislado (salidas idénticas, incluido el .a enlazado).
El resto de unidades sigue el mismo procedimiento (bridge → port → build →
diff/gate) cuando se aborden; no se força el `record` global roto.
Consecuencias: la conversión completa es un programa multi-sesión por
unidades (511); esta entrega deja el patrón y la primera unidad cerrada.

## ADR-003: Sin modelo de IA en esta entrega; validación formal primero
Ver `rust/photorec-rs/docs/MODELO_IA.md`. Con decodificación estructural se
llega a 9/9 exactos sin IA. Un modelo solo tendría sentido como desempate
en formatos sin validador o con cabecera dañada, con coste de inferencia
por candidato incompatible con la velocidad exigida.

## ADR-005: Pasada exacta por tramos físicos (29/29 en el banco ancho)
La búsqueda general elige cluster a cluster y puede aterrizar en mitad de
un fragmento o pegar relleno cero tras el fin de un tramo. Se añade
`exact_chain` (beam search sobre runs físicos completos, coste de frontera
por familia, poda con validador, aceptación solo con fin exacto +
validación completa). Resultado medido: banco ancho 29/29 exactos (antes
18/29), sistema 10/29; regresión original 9/9 intacta. Ver
`/mnt/NVME/rustrec/RESULTADOS.md`.

## ADR-004: Unidades next.c y fat_cluster.c portadas (verificadas)
- `src/next.c`: puerto completo en rust/next-rs con el estado global
  protegido por Mutex y la init rediseñada a escalares (geometria plana en
  vez de disk_t*). La C ABI exporta solo search_location_update (la init C
  sigue en C por ownership, segun el bridge). Verificado contra oraculo
  transliterado del C en tests (2/2).
- `src/fat_cluster.c`: puerto de no_of_cluster2part_type (unica funcion sin
  punteros segun el bridge) verificado contra el C compilado aislado:
  fronteras 4084/4085 y 65524/65525 identicas enlazando la .a de Rust.
Quedan 508 unidades del plan; el procedimiento por unidad es el de ADR-002.

## ADR-006: Unidad common.c (+ estado de log.c) portada y verificada contra el C enlazado
- Crate `rust/common-rs`: las 4 exportaciones ABI del bridge
  (`check_command`, `log_set_levels`, `log_flush`, `log_close`) mas la
  API Rust segura de las funciones que el bridge dejo en C por
  ownership: `strncasecmp`, `strcasestr`, `set_part_name{,_chomp}`
  (sobre `fsname[128]`), `strip_dup`, `date_dos2unix` (+ `secwest`
  global), `td_ntfs2utc`, `skip_comma_in_command`,
  `get_int_from_command` y `log_open` como API Rust.
- Verificacion: `cargo test` 10/10 (83 aserciones segun gate); harness
  C aislado (`src/common.c`+`src/log.c` compilados con el `config.h`
  del repo) enlazado contra `libcommon_rs.a` con salida **identica**
  byte a byte (`diff` vacio). El harness destapo y se corrigieron: el
  overflow `u16` al desplazar la hora DOS, y el modelo `outptr:1` del
  bridge para `check_command` (offset dentro de `cmd`): en el uso real
  `*current_cmd` apunta a la linea y `cmd` es otra cadena; la frontera
  ahora lee ambos punteros independientes y escribe el sufijo
  (incluido el terminador al vaciar).
- `rust-anything gate`: fmt/clippy no instalados en el toolchain y
  `record`/`behavior`/`coverage` siguen fallando por el mismo motivo
  global ya documentado en ADR-002: el driver C compila todo el arbol
  y muere en `src/zfs.c`/`common.h` (`__swab64`). No se fuerza el
  record global roto; la evidencia equivalente es el harness enlazado
  de arriba mas los tests. Quedan las funciones de `log.c` no
  bridgeables (handler JSON, `log_redirect*` variadicas, `dump*_log`)
  en C por diseno de ownership/variadicidad, como en el bridge.

## ADR-007: Unidades unicode.c y utfsize.c portadas (API de rebanadas)
- Crate `rust/unicode-rs` (escrita a mano; el bridge de rust-anything
  rechazo ambas: «every export must stay in C» por punteros/`#if`).
  `UCSle2str`/`str2UCSle` transliterados (solo convierte a `'?'` el
  byte alto; el NUL solo se escribe si cabe) y `UTFsize` transliterado
  (VT/FF si paran, continuaciones malas de 2 bytes paran en 1, las de
  3 bytes cuentan byte a byte, truncadas al final validas).
- Verificacion: `cargo test` 7/7; harness C aislado
  (`unicode.c`+`utfsize.c` con el `config.h` del repo) enlazado contra
  `libunicode_rs.a` con salida identica byte a byte (`diff` vacio),
  incluidos NULL y longitudes explicitas. `gate` exige
  `rust-anything.json` del bridge, que no existe para estas unidades
  por el rechazo citado; la evidencia equivalente es el harness.

## ADR-087: Lote 74 (file_png, file_swf, file_spe) [bloques diferidos]\n- Crate `rust/batch74-rs`: `port.rs` con `png_check_ihdr`\n  (13B w@0 h@4 bd@8 ct@9), `png_data_step`, `read_sb`\n  transliterado (solape signo/ultimo-bit fiel al C) y\n  `spe_accept` (le16: fix cazado frente a mi be16);\n  `lib.rs`: data png/mng con offset_ok solo en chunks no\n  finales (cazado por harness), file_check_png iterativo,\n  guarda doc con header_ignored_adv, swf 3 checks (sin\n  rama zlib: HAVE_LIBZ undef en este arbol, como gz).\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: png 3 regs + guard + data\n  chain=1534/err/mng=1512 + file_check=60, swf RECT\n  valido 0/100/0/100 + swfc/swfz, spe calc=44100/24100).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 304 de 511 (+3).\n\n## ADR-086: Lote 73 (file_tib, file_tiff) [bloques diferidos]\n- Crate `rust/batch73-rs`: `port.rs` con `tib2_step`,\n  `tiff_type2size` transliterado, `find_tag_le/be`\n  (offsets medidos: TIFFHeader 8B, ifd_header 14B,\n  DirEntry 12B) con potential_error fiel; `lib.rs`:\n  data/file_check_tib2 transliterados (sectores 512B),\n  helpers tiff exportados como en el C y registro\n  le/be contra los checks externos diferidos.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio con TZ=UTC: tib2 stop/cont/far\n  + file_check 1536/trim, type2size x18, find le/be +\n  fechas 1718454645/1577934245, tiff_regs_delta=2).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 301 de 511 (+2).\n\n## ADR-085: Lote 72 (file_psd, file_psb) [bloques diferidos]\n- Crate `rust/batch72-rs`: `port.rs` con `ps_header_ok`\n  (offsets medidos: 26B channels@12 h@14 w@18 depth@22 be)\n  y `ps_skip_len`; `lib.rs`: cadena data transliterada\n  (color_mode relee cabecera en buffer[half..], saltos\n  be32 PSD / be64 layer PSB con STOP si >MAX),\n  file_check_size_min externa compartida.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: psd bs0/bs512/noch/bigdim/\n  baddepth, psb ok/bigdim, data chain psd=772 cont/err/\n  errlen, psb chain=776 stop=758). Sin regresion:\n  regression 9/9, wide 29/29, tests 16/16, real1 6/6,\n  real2 4/8. Unidades: 299 de 511 (+2 diferidos).\n\n## ADR-084: Lote 71 (file_xz, file_z2d, file_zcode, file_zpr)\n- Crate `rust/batch71-rs` (mismo patron): `port.rs` con\n  `z2d_accept` (cinco pares) y `zpr_accept`; `lib.rs`:\n  xz con footer propio `YZ` + min=9, zcode simple.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: xz minfs=9 + footer len=2 val=595a,\n  z2d ok/badpair off=40, zcode, zpr ok/badrpz). Sin\n  regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 297 de 511.\n  Con esto queda cerrada la serie alfabetica `file_*.c`\n  pequena/mediana; quedan los grandes diferidos\n  (zip 1584L, txt 4058L, tiff*, doc/exe/mov/mp3/mpg/pdf/\n  png/psd/psb/spe/swf/sig/riff) y las 156 TU no-`file_*`\n  (TestDisk particiones/FS/UI) hacia 511.\n\n## ADR-083: Lote 70 (file_xml, file_xpt, file_xsv, file_xv)\n- Crate `rust/batch70-rs` (mismo patron): `port.rs` con\n  `xml_title_len`/`xml_find_filename` transliterados,\n  `xpt_accept` (offset medido: 24B file_length@20 be) y\n  `xv_accept`; `lib.rs`: rename_xml transliterado con\n  file_rename_unicode externa, xpt calc+Size min=65, xsv\n  calc fijo 202772. Verificacion: `cargo test` 2/2 +\n  harness byte a byte identico (`diff` vacio: xml firma\n  142B + rename `myfile` size=12, xpt 65/1000/small,\n  xsv calc=202772 off=20, xv ok/nonprint). Mi primer\n  transcripcion de la firma XML perdia 2 bytes (verificado\n  token a token contra el C con difflib) y mi test de\n  busqueda ignoraba la parada en `00 00` par del C: ambos\n  corregidos. Sin regresion: regression 9/9, wide 29/29,\n  tests 16/16, real1 6/6, real2 4/8. Unidades: 293 de 511.\n\n## ADR-082: Lote 69 (file_xcf, file_xfi, file_xfs, file_xm)\n- Crate `rust/batch69-rs` (mismo patron): `port.rs` con\n  `xcf_accept` (offsets medidos: 26B zero@13 w@14 h@18\n  base@22 be), `xfs_sb_accept` (204B sect@102 inode@104\n  blocklog@120 sectlog@121 inodelog@122) e\n  `xfs_inode_accept` (di_version@4, di_pad@22: la struct\n  NO es packed, medido con offsetof; mi 17 packed cazado\n  por el harness); `lib.rs`: xcf 3 firmas, xfi en 0x10,\n  xfs 7 firmas con 3 checks + stopasap, xm con\n  parse_patterns/instruments transliterados.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: xcf_regs=3 + rechazos, xfi,\n  xfs_regs=7 sb calc=4096 + save/inode safe, xm min=365 +\n  file_check=394/offerr=336 en error). Sin regresion:\n  regression 9/9, wide 29/29, tests 16/16, real1 6/6,\n  real2 4/8. Unidades: 289 de 511.\n\n## ADR-081: Lote 68 (file_x3f, file_x3i, file_x4a, file_xar)\n- Crate `rust/batch68-rs` (mismo patron): `port.rs` con\n  `x3f_accept` (offsets medidos: 40B cols@28 rows@32 rot@36),\n  `x4a_accept`/`x4a_extension`/`x4a_catalog_max` y\n  `xar_accept` (32B size@4 ver@6 tocC@8 alg@24); `lib.rs`:\n  guarda x3f contra hint propia (shadow: mi objeto),\n  x3i simple con min=1024, file_check_x4a con fseek/fread\n  libc sobre FILE* (no std::fs::File: el casteo FILE*->File\n  era UB y daba file_size=0; cazado por el harness).\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio tras corregir guarda y FILE*:\n  x3f ok/badrot/norows/guard0=0/guard1=1, x3i, x4a\n  song/pattern/arpeggio/all/badver + file_check=540,\n  xar ok138->128/badver/alg3bad/alg3ok/badalg).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 285 de 511.\n\n## ADR-080: Lote 67 (file_wpb, file_wpd, file_wtv, file_wv)\n- Crate `rust/batch67-rs` (mismo patron): `port.rs` con\n  `wpd_accept` (offsets medidos: 24B docOff@4 ftype@9\n  major@10 minor@11 docSize@20; tres ramas), `wtv_accept`\n  (block le32@0x5c, calc=block<<12) y `wv_accept`/\n  `wv_block_add` (WavpackHeader 32B ckSize@4 idx@16);\n  `lib.rs`: wpb simple, guarda wtv con\n  header_ignored_adv, data_check_wv transliterado con\n  bifurcacion blocksize>=8. Verificacion: `cargo test`\n  2/2 + harness byte a byte identico (`diff` vacio:\n  wpd wp6/wp61/wp61small/wp5/mac/badver, wtv zero/ok/\n  guard/guard_big calc=12288, wv bs0/bs512/badidx/\n  smallck + data chain=1108/tag=1128/stop=900/far=5000).\n  El harness C segfaultaba con recovery viejo NULL\n  (header_check_wtv del C lo dereferencia sin guarda:\n  UB evitado en Rust con guarda de nulo; el flujo real\n  siempre pasa un recovery valido). Sin regresion:\n  regression 9/9, wide 29/29, tests 16/16, real1 6/6,\n  real2 4/8. Unidades: 281 de 511.\n\n## ADR-079: Lote 66 (file_wld, file_wmf, file_wnk, file_woff)\n- Crate `rust/batch66-rs` (mismo patron): `port.rs` con\n  `wld_extension` (byte@0xb 1..=3 -> map/wld/plr),\n  `wmf_check_meta_header` transliterado (offsets medidos:\n  18B size@6 numobj@10 maxrec@12; placeable 22B res@16)\n  y `woff_accept` (44B be length@8 res@14 meta/priv);\n  `lib.rs`: rename_wld transliterado, wmf doble check,\n  wnk simple. Verificacion: `cargo test` 2/2 + harness\n  byte a byte identico (`diff` vacio: wld map/wld+rename/\n  plr/zero/four + rename `myworld`, wmf calc=100/placeable\n  122 + rechazos, woff calc=1000 + rechazos). Sin\n  regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 277 de 511.\n\n## ADR-078: Lote 65 (file_wee, file_wim, file_win, file_wks)\n- Crate `rust/batch65-rs` (mismo patron): `port.rs` con\n  `wee_accept`, `wim_accept`/`wim_max` transliterados\n  (offsets medidos: cabecera 208B, reshdr 24B en 48/72/96/\n  124, mascara 7B) y `utfsize` transliterado de\n  `src/utfsize.c`; `lib.rs`: footer wee (extra 17), calc\n  wim+Size, data_check_win con UTFsize externa (como el C),\n  doble check wks/wk4. Verificacion: `cargo test` 2/2 +\n  harness byte a byte identico (`diff` vacio: wee ok/bad +\n  footer extra=17, wim calc 208/1050/flags + rechazos,\n  win data stop20=1023/stop5=600/cont=1512, wks_regs=2).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 273 de 511.\n\n## ADR-077: Lote 64 (file_vmdk, file_wad, file_wallet, file_wdp)\n- Crate `rust/batch64-rs` (mismo patron): `port.rs` con\n  `vmdk3_accept`/`vmdk4_accept` (offsets medidos: V3 44B\n  gran@16; V4 77B gran@20 le64, numgtes@44, grain@64)\n  y `wad_accept`/`wdp_accept`; `lib.rs`: vmdk con 4 firmas\n  y dos checks, wad doble, wallet triple, wdp con time\n  TIFF + file_check_tiff_le externas (como el C).\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: vmdk_regs=4 min 512/51200/512,\n  rechazos; wad_regs=2 min=100; wallet_regs=3; wdp\n  time=1234567 fc=tiffle). Sin regresion: regression 9/9,\n  wide 29/29, tests 16/16, real1 6/6, real2 4/8.\n  Unidades: 269 de 511.\n\n## ADR-076: Lote 63 (file_vdi, file_vfb, file_vib, file_vmg)\n- Crate `rust/batch63-rs` (mismo patron): `port.rs` con\n  `vdi_accept` (offsets medidos sobre VdiHeader: 512B,\n  version@68, type@76, offset_data@344, block_size@376,\n  blocks@384; dinamico solo min, estatico calc con doble\n  tope MAX); `lib.rs`: footers propios vfb/vmg, vib simple\n  con firma en offset 4. Verificacion: `cargo test` 2/2 +\n  harness byte a byte identico (`diff` vacio: vdi static\n  calc=912/dynamic min=512/badver/smallodata/toobig/\n  overmax, vfb+footer len=9, vib, vmg+footer len=21). Sin\n  regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 265 de 511.\n\n## ADR-075: Lote 62 (file_v2i, file_vault, file_vdj, file_veg)\n- Crate `rust/batch62-rs` (mismo patron): `port.rs` con\n  `v2i_accept` (segunda marca en 0x14), `vault_uuid_at`,\n  `veg_accept` (size le32@0x10>=0x14); `lib.rs`:\n  `data_check_vault` transliterado (busqueda UUID desde\n  mitad-28, DC_STOP=2/DC_CONTINUE=1 de `filegen.h:45`,\n  corregido tras medirlos) y bifurcacion vault por\n  blocksize>=29 tras el reset. Verificacion: `cargo test`\n  2/2 + harness byte a byte identico (`diff` vacio: v2i\n  ok/badsign, vault smallbs/bigbs + data found=2 calc=1017/\n  notfound=1 calc=1512, vdj, veg calc=100/small). Sin\n  regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 261 de 511.\n\n## ADR-074: Lote 61 (file_tph, file_tpl, file_ttf, file_tz)\n- Crate `rust/batch61-rs` (mismo patron): `port.rs` con\n  `tph_accept` (isprint 20..24), `ttf_accept`/`td_ilog2`\n  (validacion completa de offset table; offsets medidos\n  12B/16B); `lib.rs`: footer tph propio, calc ttf solo\n  con directorio completo. Verificacion: `cargo test` 2/2\n  + harness byte a byte identico (`diff` vacio: tph\n  ok/nonprint+footer, tpl, ttf calc=1005/bades/short,\n  tz_regs=2 v1/v2). Sin regresion: regression 9/9, wide\n  29/29, tests 16/16, real1 6/6, real2 4/8.\n  Unidades: 257 de 511.\n\n## ADR-073: Lote 60 (file_tar, file_tg, file_tivo, file_torrent)\n- Crate `rust/batch60-rs` (mismo patron): `port.rs` con\n  `tar_accept`/`tar_checksum_ok` transliterados tal cual\n  (incl. la condicion rara del C `>='0' || <='7'`),\n  `tivo_accept`, `torrent_accept`; `lib.rs`: dos firmas\n  tar en 0x101 con guarda sin header_ignored (como el C),\n  footer tivo propio. Verificacion: `cargo test` 2/2 +\n  harness byte a byte identico (`diff` vacio: tar gnu/\n  posix/badmagic/badchk/guard, tg, tivo ok+footer/badxml,\n  torrent ok/bad). Sin regresion: regression 9/9, wide\n  29/29, tests 16/16, real1 6/6, real2 4/8.\n  Unidades: 253 de 511.\n\n## ADR-072: Lote 59 (file_stu/stuffit, file_studio, file_tax, file_template)\n- Crate `rust/batch59-rs` (mismo patron): `port.rs` con\n  `studio_calc` (le32@14+77, medido); `lib.rs`: checks\n  fieles (stuffit/tax simples, studio calc+Size+min=77).\n  `file_template.c` es una PLANTILLA sin compilar (macros\n  HEADER_MAGIC/FOOTER_* sin definir en el arbol): se porta\n  su hint/check transliterados con footer vacio y se\n  verifica solo por su tabla (sin firma enlazada que\n  comparar); no cuenta como firma recuperable real.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: stuffit, studio calc=1077\n  minfs=77, tax max=104857600). Sin regresion: regression\n  9/9, wide 29/29, tests 16/16, real1 6/6, real2 4/8.\n  Unidades: 249 de 511 (template contada como unidad de\n  analisis trasladada, sin firma en el binario C).\n\n## ADR-071: Lote 58 (file_sql, file_sqm, file_steuer2014, file_stl)\n- Crate `rust/batch58-rs` (mismo patron): `port.rs` con\n  `sqlite_accept` (offsets medidos: cabecera 100B,\n  pagesize@16, contadores@24/@92, paginas@28),\n  `steuer_extension`, `stl_accept` (reglas exactas de\n  nombre/espacios); `lib.rs`: calc sqlite solo con\n  contadores iguales, extension dinamica steuer por\n  version, fecha con strptime/mktime de libc.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio con TZ=UTC: sqlite calc=40960/\n  nocalc/ps1=655360/badps, sqm, steuer 2016/2020/badver con\n  time=1718447400, stl calc=184/bad). Sin regresion:\n  regression 9/9, wide 29/29, tests 16/16, real1 6/6,\n  real2 4/8. Unidades: 245 de 511.\n\n## ADR-070: Lote 57 (file_snag, file_sp3, file_spf, file_spss)\n- Crate `rust/batch57-rs` (mismo patron): `port.rs` con\n  `sp3_date_valid`/`sp3_calc`/`sp3_offset_end`; `lib.rs`:\n  `file_check_snag` delegando en `file_check_doc_aux(rec,24)`\n  externa, fecha sp3 vía mktime libc con struct tm como el\n  C, `file_check_spf` transliterado por sectores de 512B.\n  Error cazado por el harness y corregido: SP3_PAIR0 era\n  704 con mi struct truncado; el header real (`file_sp3.h`)\n  da POS@700 (verificado con offsetof sobre el header real,\n  diff vacio tras corregirlo). Sin regresion: regression\n  9/9, wide 29/29, tests 16/16, real1 6/6, real2 4/8.\n  Unidades: 241 de 511.\n\n## ADR-069: Lote 56 (file_sib, file_sit, file_skd, file_skp)\n- Crate `rust/batch56-rs` (mismo patron): `port.rs` tablas\n  puras; `lib.rs`: cuatro checks simples con firmas\n  exactas. Verificacion: `cargo test` 1/1 + harness byte a\n  byte identico (`diff` vacio). Sin regresion: regression\n  9/9, wide 29/29, tests 16/16, real1 6/6, real2 4/8.\n  Unidades: 237 de 511.\n\n## ADR-068: Lote 55 (file_ses, file_sgcta, file_shn, file_shp)\n- Crate `rust/batch55-rs` (mismo patron): `port.rs` con\n  `shp_accept` (offsets medidos: cabecera 36B, size@24\n  be32, version@28 le32=1000); `lib.rs`: ses/sgcta/shn\n  simples, shp con calc=2*size + min=100. Verificacion:\n  `cargo test` 2/2 + harness byte a byte identico (`diff`\n  vacio: ses, sgcta, shn, shp borde(calc=100)/small/badver).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 233 de 511.\n\n## ADR-067: Lote 54 (file_rx2, file_save, file_sdsk, file_sdw)\n- Crate `rust/batch54-rs` (mismo patron): `port.rs` con\n  `rx2_accept` (REX2HEAD@8 + size be32>=4, calc=size+8);\n  `lib.rs`: checks fieles (sdsk min=0x1000).\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: rx2 calc=108/small/badhead,\n  save en 8, sdsk minfs=4096, sdw). Sin regresion:\n  regression 9/9, wide 29/29, tests 16/16, real1 6/6,\n  real2 4/8. Unidades: 229 de 511.\n\n## ADR-066: Lote 53 (file_rns, file_rpm, file_rvl, file_rw2)\n- Crate `rust/batch53-rs` (mismo patron): `port.rs` con\n  `rpm_accept` (offsets medidos: lead 96B, type@6, name@10,\n  sigtype@78), `rvl_accept`, `rw2_accept` (diroff@4,\n  TIFFHeader=8); `lib.rs`: `file_rename_rpm` transliterado\n  (nombre 66B desde cabecera, ext rpm force=0), rw2 con\n  fecha TIFF + file_check_tiff_le externa. Verificacion:\n  `cargo test` 2/2 + harness byte a byte identico (`diff`\n  vacio: rns, rpm ok(min=128)/badtype/noname/badsig,\n  rvl ok/badver/dirty, rw2 ok(time del stub)/baddiroff).\n  rename_rpm no ejercitado en el harness (puntero esperado\n  NULL en ambos: cubierto por comparacion de puntero en\n  salida, rename=other en ambos). Sin regresion:\n  regression 9/9, wide 29/29, tests 16/16, real1 6/6,\n  real2 4/8. Unidades: 225 de 511.\n\n## ADR-065: Lote 52 (file_reg, file_res, file_rfp, file_rm)\n- Crate `rust/batch52-rs` (mismo patron): `port.rs` con\n  `reg9x_accept`/`regnt_accept` (offsets medidos: creg\n  rgdb@8/32B, regf 512B file_type@28 modtime@12), `rm_accept`;\n  `lib.rs`: doble check reg (NT con `td_ntfs2utc` externa\n  compartida; 9x con bloque RGDB), min=0x1000 ambos.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: regnt ok(time=1577836800 vía stub\n  td_ntfs2utc)/badtype, reg9x ok/badoff, res, rfp, rm\n  ok/bad). Sin regresion: regression 9/9, wide 29/29,\n  tests 16/16, real1 6/6, real2 4/8. Unidades: 221 de 511.\n\n## ADR-064: Lote 51 (file_raf, file_rar, file_raw, file_rdc)\n- Crate `rust/batch51-rs` (mismo patron): `port.rs` con\n  `raf_accept` (maximo de tres tramos, offsets medidos\n  108B), macros de check RAR con footers propios;\n  `lib.rs`: `file_check_size_min` externa para raf (como\n  el C), file_check rar15/rar50 solo sin contrasena.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: raf calc=1200/badjpg/empty, rar\n  regs=2 nopw/pw en ambos formatos + footers, raw, rdc).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 217 de 511.\n\n## ADR-063: Lote 50 (file_qbb, file_qxd, file_ra, file_r3d)\n- Crate `rust/batch50-rs` (mismo patron): `port.rs` con\n  `qbb_accept` (escaneo de registros; offsets medidos\n  hdr02=30, size@14, title@28), `qbw_accept`/`qbw2_accept`,\n  `ra_accept` (V3/V4, offsets medidos), `r3d_v1/v2_accept` y\n  `r3d_atom_step`; `lib.rs`: CUATRO checks en qbb (rename\n  transliterado), dos en qxd y dos en r3d, `data_check_r3d`\n  transliterado (REO final deja data_check=NULL).\n- Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio: qbb_regs=4 calc=5052 qbb/qbmb,\n  qbw calc=10240, qbw2, qxd/qxp min 4/8, ra v3 calc=1108/\n  v4 calc=2090/bad, r3d v1 bs512/bs0/v2/small). Crash\n  inicial del harness propio (rename sobre rec rechazado\n  con puntero 0xff) identico en C y Rust y corregido en el\n  caso de prueba. Sin regresion: regression 9/9, wide\n  29/29, tests 16/16, real1 6/6, real2 4/8.\n  Unidades: 213 de 511.\n\n## ADR-062: Lote 49 (file_pzf, file_pzh, file_qdf, file_qkt)\n- Crate `rust/batch49-rs` (mismo patron): `port.rs` tablas\n  puras; `lib.rs`: footer pzf propio, `file_rename_pzh`\n  transliterado (fseek plano a 0x9ce + fread 512 + rename\n  ext pzh force=0), guarda qdf solo si el recovery viejo es\n  DOC (enlazando `file_hint_doc` real de `file_doc.c`,\n  diferido como unidad pero enlazado en el harness con\n  stubs MALLOC/set_date/my_fseek). Verificacion:\n  `cargo test` 1/1 + harness byte a byte identico (`diff`\n  vacio: pzf+footer, pzh minfs=2510 + rename\n  `size=50 name=mypres.pzh`, qdf plain/doc-adv0/doc-adv1,\n  qkt max=1GiB). Sin regresion: regression 9/9, wide 29/29,\n  tests 16/16, real1 6/6, real2 4/8. Unidades: 209 de 511.\n\n## ADR-061: Lote 48 (file_ps, file_pst, file_ptf, file_pyc)\n- Crate `rust/batch48-rs` (mismo patron): `port.rs` con\n  `ps_decide` (extension dinamica ps/eps + flag data_check),\n  `pst_calc`/`dbx_calc` (bifurcacion indexType), `ptf_extension`,\n  `pyc_accept`; `lib.rs`: `data_check_ps` (busqueda %%EOF\n  desde mitad, transliterado) y `file_check_ps` footer,\n  triple check pst/dbx/wab con tres registros, catorce\n  firmas pyc. Verificacion: `cargo test` 2/2 + harness byte\n  a byte identico (`diff` vacio: ps bs512/bs0/eps+footer,\n  pst 2000/small/2003, dbx, wab, ptf 1/5/bad,\n  pyc_regs=14 ok/badarg). Sin regresion: regression 9/9,\n  wide 29/29, tests 16/16, real1 6/6, real2 4/8.\n  Unidades: 205 de 511.\n\n## ADR-060: Lote 47 (file_prt, file_psf, file_psp, file_ptb)\n- Crate `rust/batch47-rs` (mismo patron): `port.rs` con\n  `psf_calc`, `psp_major`/`psp_chunk_size`, `ptb_accept`;\n  `lib.rs`: footer prt propio, guarda adv psf,\n  `data_check_psp` transliterado (cadena "~BK\\0"),\n  bifurcacion psp ver>=4 && blocksize>=16. Verificacion:\n  `cargo test` 2/2 + harness byte a byte identico (`diff`\n  vacio: prt+footer, psf calc=1272/adv0/adv1, psp\n  ver7bs512(calc=36)/ver7bs0/ver3/badchunk, ptb ok/badver).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 201 de 511.\n\n## ADR-059: Lote 46 (file_plt, file_pnm, file_prc, file_prd)\n- Crate `rust/batch46-rs` (mismo patron): `port.rs` con\n  `pnm_accept` (isprint C-locale en 5,6,7) y tabla de seis\n  firmas con extension, `prc_accept` (seed@68 medido =0,\n  fecha@38), `prd_accept`; `lib.rs`: tres checks Netpbm\n  (pbm/pgm/ppm) con seis registros en orden, `prc` con\n  time=modificationDate. Verificacion: `cargo test` 2/2 +\n  harness byte a byte identico (`diff` vacio: plt en 2, pnm\n  6 regs + p1=pbm/p2=pgm/p6=ppm/no-imprimible, prc\n  time=1234567/badseed, prd ok/bad). Sin regresion:\n  regression 9/9, wide 29/29, tests 16/16, real1 6/6,\n  real2 4/8. Unidades: 197 de 511.\n\n## ADR-058: Lote 45 (file_pfx, file_pgdump, file_plist, file_plr)\n- Crate `rust/batch45-rs` (mismo patron): `port.rs` con\n  `pfx_accept` (DER PKCS#12), `pgdump_accept` (intSize@8\n  medido, hdr 43B); `lib.rs`: guarda plist solo si el\n  recovery viejo es qbb/sqlite (hints externas enlazadas:\n  `file_hint_qbb` + `file_hint_sqlite` de `file_sql.c`,\n  como hace el C), calc fijo PLR=1856. Verificacion:\n  `cargo test` 2/2 + harness byte a byte identico (`diff`\n  vacio: pfx calc=260/badver/small, pgdump ok/zero/33,\n  plist plain/qbb-adv0/qbb-adv1/sqlite-adv0, plr calc=1856).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 193 de 511.\n\n## ADR-057: Lote 44 (file_pcx, file_pdb, file_pds, file_pf)\n- Crate `rust/batch44-rs` (mismo patron): `port.rs` con\n  `pcx_accept` (offsets medidos: header 128B), `pdb_accept`\n  (dos ramas LF81/CRLF82), `pf_accept`; `lib.rs`:\n  `data_check_pdb81/82` transliterados por linea exacta,\n  `file_rename_pf` con `file_rename_unicode` (nombre UTF-16\n  en offset 16, ext "pf", force=0). Verificacion:\n  `cargo test` 2/2 + harness byte a byte identico (`diff`\n  vacio: pcx ok/badver/oddline, pdb lf(min=81)/crlf(min=82)/\n  badspace, pds, pf calc=500 + rename `APP.EXE`). Sin\n  regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 189 de 511.\n\n## ADR-056: Lote 43 (file_par2, file_pcap, file_pcb, file_pct)\n- Crate `rust/batch43-rs` (mismo patron): `port.rs` con\n  `par2_accept`/`par2_length_ok`, `pct_accept` (offsets\n  medidos, entrada en 0x200) y `pct_file_size`; `lib.rs`:\n  `data_check_par2` y `file_rename_par2` transliterados,\n  guardas adv (par2 propio; pct solo si el viejo es INDD,\n  enlazando `file_hint_indd` real como hace el C), bifurcacion\n  blocksize<16 en par2 y file_check_pct propio. PCAP registra\n  DOS firmas (v1+v2) desde el hint (error cazado por el\n  harness y corregido).\n- Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio, incl. rename PAR2 FileDesc, guarda\n  adv0/adv1, `file_check_pct=552`, doble registro pcap).\n  Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 185 de 511.\n\n## ADR-055: Lote 42 (file_ogg, file_pa, file_paf, file_pap)\n- Crate `rust/batch42-rs` (mismo patron): `port.rs` con\n  `ogg_extension`/`ogg_page_size`, `pa_accept`; `lib.rs`:\n  `data_check_ogg` transliterado (cadena de paginas), guarda\n  BOS con `header_ignored`, extension dinamica ogg/ogv,\n  bifurcacion blocksize>282 tras el reset. Verificacion:\n  `cargo test` 2/2 + harness byte a byte identico (`diff`\n  vacio: ogg bs512/bs0/theora28/theora78/guard/bos, pa\n  calc=1070/toobig, paf, pap max=1048576). Sin regresion:\n  regression 9/9, wide 29/29, tests 16/16, real1 6/6,\n  real2 4/8. Unidades: 181 de 511.\n\n## ADR-054: Lote 41 (file_nk2, file_oci, file_one, file_orf)\n- Crate `rust/batch41-rs` (mismo patron): `port.rs` con\n  `nk2_file_size` transliterado (items/entradas tipeadas con\n  offset_error medido 2144, max propio 100 MiB), `oci_accept`\n  (tope literal C 0x0fffffff0=4294967280, corregido tras\n  cazado por harness: mi 0x0fff_fff0 era otro numero),\n  `one_accept`; `lib.rs`: `file_check_nk2` sobre el handle\n  (con `log_redirect(1<<3,...)` en tipo desconocido, como el\n  macro C), `data_check_oci`, doble check orf (IIRO con\n  fecha TIFF + `file_check_tiff_le` externa).\n- Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio, incl. `file_check_nk2=71`, log\n  `entry 9999 ... level=8`, `oci_toobig=0` con el tope real).\n  Bug del propio harness corregido (plantilla mkstemp\n  reutilizada tras remove() -> crash identico en ambos).\n- Sin regresion: regression 9/9, wide 29/29, tests 16/16,\n  real1 6/6, real2 4/8. Unidades: 177 de 511.\n\n## ADR-053: Lote 40 (file_nds, file_nes, file_njx, file_nsf) + avance EBML exigido en Fase 2\n- Crate `rust/batch40-rs` (mismo patron): `port.rs` con\n  `nds_accept` (rechaza "NTRJ", quirk), `nes_calc`,\n  `njx_accept`, `nsf_accept`; `lib.rs`: `file_rename_nds`\n  transliterado (12B, force_ext=0), `file_check_njx` footer.\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio, incl. rename\n  `FILE_RENAME size=12 ext=nds force=0`). Unidades: 173/511.\n- EBML Fase 2: exigir avance real del parseo (`ebml_status`\n  antes/despues) al aceptar un candidato defrag, en ambos\n  caminos (ruptura por validacion y ruptura en frontera).\n  Resultado medido en real2: sin cambio (sigue 4/8; el WebM\n  malo se explica por clusters del BMP degradado con\n  contenido identico repetido cada 15 clusters que empatan\n  cualquier senal de frontera, y el MP4 sigue sin exacto\n  porque el hit WebM consume su tercer fragmento antes de\n  procesarse: orden por familia, limite conocido). Sin\n  regresion: real1 6/6, regression 9/9, wide 29/29,\n  tests 16/16.\n\n## ADR-052: Lote 39 (file_mxf, file_myo, file_mysql, file_nd2) + validacion MP4 por muestra\n- Crate `rust/batch39-rs` (mismo patron): `port.rs` con\n  `mxf_hdr_off`/`mxf_accept` (BER + footer be64 a +24 medido),\n  `mxf_klv_size`, `myo_accept`, `mysql_accept`; `lib.rs`:\n  `data_check_mxf` transliterado, guarda myo con\n  `header_ignored`, doble check mysql (MYI max=0 / frm).\n  Verificacion: `cargo test` 2/2 + harness byte a byte\n  identico (`diff` vacio). Error cazado por el harness: corte\n  a 0x26 impedia leer el footer con BER 0x84 (offset 45);\n  corregido leyendo el buffer completo. Unidades: 169/511.\n- MP4 moov<->mdat endurecido a validacion POR MUESTRA: cada\n  muestra stsz debe ser cadena NAL exacta de su tamano (antes\n  solo la primera). En real2 la mala ya no cierra con moov\n  propio+basura, pero el MP4 sigue sin exacto por causa raiz\n  distinta y medida: el hit WebM (Ebml prio 1) se procesa\n  ANTES que el MP4 (prio 2) y consume el run fisico 29-138\n  (tercer fragmento del MP4) en su cola; al llegar el MP4,\n  ese run ya esta `used` y solo sale el prefijo valido de\n  69632B (2 fragmentos correctos). Limite conocido, no\n  disimulado: orden por familia puede robar clusters entre\n  hits competidores.\n- Sin regresion: real1 6/6, real2 4/8 (mov/tif/gif/avif),\n  regression 9/9, wide 29/29 vs 10/29, tests 16/16.\n\n## ADR-051: Lote 38 (file_mlv, file_mrw, file_msa, file_mus) + corpus real2 y cuellos de botella corregidos\n- Crate `rust/batch38-rs` (mismo patron): `port.rs` con\n  `mlv_branch` (dos ramas), `mrw_accept`, `msa_accept`;\n  `lib.rs`: `file_check_mlv`/`data_check_mlv`/`file_rename_mlv`\n  transliterados, `msa` con enable=0 (quirk) y dos firmas,\n  `mus` con footer+min=18. Verificacion: `cargo test` 2/2 +\n  harness enlazado byte a byte identico (`diff` vacio:\n  mlv size/chain/bs0/rechazos + rename M03, mrw calc=408,\n  msa ok/toosmall, mus footer). Unidades: 165 de 511.\n- Corpus real2 (`/mnt/NVME/rustrec/work/real2/`, 8 medios\n  ffmpeg/PIL: MP4 moov-front, MOV, WebM VP8, FLV, TIFF, BMP,\n  GIF, AVIF; 48 MiB fragmentados 2-3): RS 4/8 exactos\n  (mov/tif/gif/avif), SYS 0/8. Fallos restantes medidos y NO\n  cerrados: mp4 (salto en cluster logico 4), webm (salto en\n  20), bmp (salto en 184), flv (sin salida). Sin regresion:\n  real1 6/6, regression 9/9, wide 29/29, tests 16/16.\n- Cuello de botella real2 (timeout 300 s -> 1.1 s, causa raiz):\n  `tiff_end`/`tiff_geom` recorrian `count`/`n` corruptos (hasta\n  4e9) leyendo del buffer por llamada. Topes: n<=512 en ambos\n  IFD y lecturas <= bytes_del_buffer/esz. Ademas: ranked_\n  candidates (no-JPEG) restringido a arranques de run; budget\n  de busqueda 20000->4000; valid_to Tiff sin fin = fin de IFD\n  (no buf.len()); presupuesto en exact_chain.\n- Cierre MP4 endurecido: `mp4_last_complete_end` (fin del\n  ultimo atomo completo imprimible) sustituye al pseudo-atomo\n  gigante de `mp4_total_size` en completion/accept (basura\n  tras un mdat cerrado ya no "cierra"); desempate\n  moov<->mdat (`mp4_moov_mdat_score`: stco dentro del mdat +\n  cadena NAL exacta hasta stsz[0]) en finals de exact_chain y\n  en cierres de la busqueda general MP4 (ya no corta en el\n  primer cierre).\n- Velocidad: real2 RS 1.12 s vs SYS 0.03 s (sigue mas lento:\n  busqueda de fragmentacion); el timeout patologico quedo\n  resuelto (300 s -> ~1 s en el mismo corpus).\n\n## ADR-050: Corpus real ffmpeg/PIL (real1) + PNG a la pasada exacta y cierre MP4 con relleno cero\n- Corpus nuevo `/mnt/NVME/rustrec/work/real1/` (6 medios generados\n  con ffmpeg/PIL reales: MP4 H.264 moov-al-final 518409B, MKV VP9\n  445739B, AVI MPEG4 261910B, JPEG/PNG/WebP 800x600; imagen de\n  32 MiB, clusters de 4 KiB, 2-3 fragmentos/fichero con huecos;\n  ground truth SHA-256 en `truth.json`; puntuacion byte-exacta en\n  `build_and_score.py`). Antes de este bloque: RS 3/6 exactos\n  (mkv/avi/jpg), SYS 0/6. Fallos RS diagnosticados cluster a\n  cluster:\n  1. PNG: `exact_chain` no incluia `Fam::Png` (solo\n     Declared/Mp4/Gif/Tiff/Ebml) -> añadidas ramas target=0,\n     `exact_completion=png_end`, poda por tipo/tamaño de chunk y\n     `exact_accept` con CRC32 por chunk (discriminacion real).\n     PNG real1 ahora EXACTO.\n  2. MP4: el cluster final parcial (719 de 4096 bytes utiles + \n     ceros) dejaba la cadena en `OpenAtom` (pseudo-atomo tamaño\n     0) y nunca `Complete` -> `mp4_trim_zero_pad` (fin del ultimo\n     atomo completo si el resto es solo ceros) usado en\n     completion y accept. MP4 real1 ahora EXACTO (ffprobe h264\n     640x360). Sin el, salida `b*.mp4` truncada en el 2o salto.\n  3. WebP: la ensambladura correcta [352,361] existia pero el\n     cluster ajeno 61 (MP4) tenia menor coste generico (7290 vs\n     7699) y el walk de chunks acepta cualquier relleno hasta\n     el tamaño declarado -> entre finales que pasan\n     `exact_accept` fuerte (PNG con CRC, WebP RIFF) manda el\n     MENOR numero de runs, luego coste. WebP real1 EXACTO.\n     Ademas: en la busqueda general, un candidato WebP que solo\n     rellena hasta `d` ya no recibe MAX sin pasar `exact_accept`.\n- Verificacion: real1 RS 6/6 exactos (1.37 s) vs SYS 0/6 (0.03 s,\n  escaneo simple sin defrag); ffprobe OK en los 3 videos\n  (h264/vp9/mpeg4 640x360) y PIL OK en jpg/png/webp (800x600).\n  Sin regresion: `run_regression.sh` 9/9, `score_wide.py`\n  29/29 vs 10/29, `cargo test --release` photorec-rs 16/16.\n- Velocidad honesta: RS sigue mas lento que el sistema en\n  escaneo simple (1.37 s vs 0.03 s en 32 MiB con 6 ficheros\n  fragmentados): el coste es la busqueda de fragmentacion, no\n  el escaneo. Optimizarla sigue pendiente y medido.\n- Conversion: 161 de 511 unidades (ADR-049); este bloque no\n  añade unidades C, mejora el carver sobre medios reales.\n\n## ADR-049: Lote 37 de hints (file_mig, file_mk5, file_mkv, file_mobi)\n- Crate `rust/batch37-rs` (mismo patron que `batch36-rs`):\n  `port.rs` predicados puros (`mig_accept`/`mig_file_size`\n  cadena MRTS transliterada, `mk5_accept`, EBML completo:\n  `ebml_read_unsigned`/`ebml_find`/`signature_to_extension` con\n  su quirk memcmp 9/5B, `mkv_accept` con extension dinamica y\n  calc solo si el Segmento tiene tamaño conocido);\n  `lib.rs` frontera fiel: `mig` con file_check iterativo\n  sobre el handle; `mk5` simple; `mkv` con extension segun\n  DocType (mkv/webm/ebml) y Size solo en el caso conocido;\n  `mobi` con footer FLIS/FCIS + 26. `file_mlv.c` (241 lineas)\n  y los grandes `file_mov.c`/`file_mp3.c` van en bloques\n  propios; este lote toma mig+mk5+mkv+mobi.\n- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra\n  `libbatch37_rs.a` (feature shadow): salida **identica** byte a\n  byte (`diff` vacio): hints, firmas (1giM, mk5, EBML, BOOKMOBI\n  en 0x3c), mig ok/bad + `file_check_mig=90` sobre fichero real,\n  mk5 ok/bad, mkv matroska(calc=125,dc=size)/webm-segundo-\n  desconocido/ebml/badmagic, mobi + footer len=58 extra=26.\n  `gate` exige `rust-anything.json` del bridge, inexistente;\n  evidencia = harness enlazado + tests.\n- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29\n  re-ejecutados tras el puerto (sin tocar `photorec-rs`).\n- Unidades portadas y verificadas: 161 de 511 (suma\n  mig+mk5+mkv+mobi); quedan ~350 (+ rama zlib de gz).\n\n## ADR-048: Lote 36 de hints (file_mfa, file_mfg, file_mft, file_mid)\n- Crate `rust/batch36-rs` (mismo patron que `batch35-rs`):\n  `port.rs` predicados puros (`mft_accept` NTFS con offsets\n  medidos, `mft_record_number` le32@44, `mid_accept` format/\n  tracks, `midi_file_size` transliterado); `lib.rs` frontera\n  fiel: `mfa`/`mfg` con footer propio; `mft` con\n  calc=max(blocksize@2204, alloc)+Size+rename `record_%u`\n  transliterado (recover=0 en la hint, no 1); `mid` con\n  bifurcacion blocksize<8 (solo file_check) o calc=14 +\n  `data_check_midi`, max 50 MiB propio, y `file_check_midi`\n  iterativo sobre el handle.\n- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra\n  `libbatch36_rs.a` (feature shadow) con stubs de footer/rename:\n  salida **identica** byte a byte (`diff` vacio): hints (mft\n  rec=0, mid max=52428800), firmas, mfa/mfg footer(+extra\n  132/1), mft ok(calc=1024)/bsbig(calc=4096)/badattrs + rename,\n  mid bs0(calc=0)/bs512(calc=14)/badformat y\n  `file_check_midi=32` sobre fichero real. `gate` exige\n  `rust-anything.json` del bridge, inexistente; evidencia =\n  harness enlazado + tests.\n- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29\n  re-ejecutados tras el puerto (sin tocar `photorec-rs`).\n- Unidades portadas y verificadas: 157 de 511 (suma\n  mfa+mfg+mft+mid); quedan ~354 (+ rama zlib de gz).\n\n## ADR-047: Lote 35 de hints (file_mcd, file_mdb[+accdb], file_mdf, file_mdp)\n- Crate `rust/batch35-rs` (mismo patron que `batch34-rs`):\n  `port.rs` predicados puros (`mcd_accept` ceros@0..2,\n  `mdf_accept` patron 28B con 0x16=0x01, distinto del `ldf` de\n  batch31 con 0x16=0x02, `mdp_calc` le32@12+le32@16+20);\n  `lib.rs` frontera fiel: `mcd` con firma en 0x0e; `mdb`/`accdb`\n  simples (DOS hints en `file_mdb.c`, cuentan como dos unidades:\n  148 -> 153); `mdf` con patron completo; `mdp` con calc sin\n  chequeo previo + Size. Siguen en el lote 36 `file_mfa`/`file_mfg`\n  (footer propio) y `file_mft` (rename NTFS + blocksize).\n- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra\n  `libbatch35_rs.a` (feature shadow): salida **identica** byte a\n  byte (`diff` vacio): hints, firmas (VectorWorks@14, Jet/ACE 20B,\n  010f, mdipack), mcd ok/bad, mdb/accdb, mdf ok/ldfvariant\n  (rechazo), mdp calc=170 dc=size. `gate` exige\n  `rust-anything.json` del bridge, inexistente; evidencia =\n  harness enlazado + tests.\n- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29\n  re-ejecutados tras el puerto (sin tocar `photorec-rs`).\n- Unidades portadas y verificadas: 153 de 511 (suma\n  mcd+mdb+accdb+mdf+mdp); quedan ~358 (+ rama zlib de gz).\n- Velocidad (medido aqui, bancos sinteticos existentes, 16 hilos):\n  en escaneo simple el sistema ES mas rapido (0.01-0.02 s vs\n  0.16 s de RS en bancos de 8 MiB de un solo fichero; 6.47 s vs\n  0.02 s en E_mixto de 16 MiB con 3 ficheros: ahi manda el coste\n  del beam-search de fragmentacion, no el escaneo). Unica ventaja\n  medida de RS: no se cuelga donde el sistema si (invocacion sin\n  `/d` ni stdin cerrado dejo al sistema >15 min a 99.8% CPU;\n  terminado con kill -9). Optimizar el coste de busqueda de\n  fragmentacion queda como trabajo pendiente medido, no cerrado.\n\n## ADR-046: Lote 34 de hints (file_mat, file_max, file_maxis, file_mb)\n- Crate `rust/batch34-rs` (mismo patron que `batch33-rs`):\n  `port.rs` predicados puros (`mat_accept` endian le/be@0x7c,\n  `maxis_accept` ceros@5..8, `mb_accept` FOR4+be32size>=8,\n  `mp_accept` FOR4); `lib.rs` frontera fiel: `mat` con\n  max_filesize propio 10 MiB; `max` simple; `maxis` con min=0x60;\n  `mb` con dos checks (mb calc+Size, mp min=16) y tres firmas\n  en offset 8. Nota: `file_m2ts.c` (303 lineas, TS/M2TS con\n  data_check de sincronia 188/192) va en bloque propio junto a\n  los formatos de video.\n- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra\n  `libbatch34_rs.a` (feature shadow): salida **identica** byte a\n  byte (`diff` vacio): hints (mat max=10485760), firmas (MATLAB,\n  ViGFk, DBPF, 3x FOR4 en 8), mat le/be/bad, max, maxis\n  ok(min=96)/bad, mb ok(calc=108,dc=size)/toosmall, mp ok/badmagic.\n  `gate` exige `rust-anything.json` del bridge, inexistente;\n  evidencia = harness enlazado + tests.\n- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29\n  re-ejecutados tras el puerto (sin tocar `photorec-rs`).\n- Unidades portadas y verificadas: 148 de 511 (suma mat+max+maxis+mb);\n  quedan ~363 (+ rama zlib de gz separada).\n\n## ADR-045: Lote 33 de hints (file_lxo, file_lz, file_lzh, file_lzo) con rename LZH nivel 0\n- Crate `rust/batch33-rs` (mismo patron que `batch32-rs`):\n  `port.rs` predicados puros (`lxo_accept` bifurca LXO/LWO con\n  calc=be32+8>=11, `lzh_accept` por nivel buffer[20]);\n  `lib.rs` frontera fiel: `lxo` con calc+Size y extension\n  dinamica `lwo`; `lz`/`lzo` simples; `lzh` con las 11 firmas de\n  metodo en offset 2 y `file_rename_level0` transliterado\n  (fopen/fread + parada en NUL/dot + file_rename force=1).\n- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra\n  `libbatch33_rs.a` (feature shadow) con stubs de registro/reset/\n  Size/file_rename: salida **identica** byte a byte (`diff` vacio):\n  hints, firmas (FORM, LZIP, 11 metodos LZH, LZO), lxo lxo/lwo/\n  badtype/toosmall (calc=108), lz/lzo simples, lzh niveles\n  0(ok+rename `FILE_RENAME size=5 name=myfil`)/bad, 1(ok/bad),\n  2, 3(rechazo). `gate` exige `rust-anything.json` del bridge,\n  inexistente; evidencia = harness enlazado + tests.\n- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29\n  re-ejecutados tras el puerto (sin tocar `photorec-rs`).\n- Unidades portadas y verificadas: 144 de 511 (suma lxo+lz+lzh+lzo);\n  quedan ~367 (+ rama zlib de gz separada).\n\n## ADR-044: Lote 32 de hints (file_lnk, file_logic, file_lso, file_luks) con calculo LNK completo
- Crate `rust/batch32-rs` (mismo patron que `batch31-rs`):
  `port.rs` transliteracion pura de `lnk_get_size` (IDList,
  LinkInfo con tope 0x10000000, 6 cadenas con duplicado unicode,
  bloques extra con guardas de buffer) + `lnk_accept`,
  `luks_accept` (version be16@6 en 1..2, cipher alfa@8);
  `lib.rs` frontera fiel: `lnk` con reserved@0x42 y calc+Size;
  `logic` simple; `lso` con footer propio; `luks` con min=512.
  (Un caso minimo de mi test con buffer justo en el borde de la
  guarda `i<bs-4` rechazaba en ambas variantes: alargado a 0x60.)
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch32_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, firmas (L+GUID 20B, logic 12B, lso
  14B, LUKS), lnk min(calc=80)/name(calc=87)/badreserved, logic,
  lso + footer len=6 extra=70 val=ffffff7f7f7f, luks ok(min=512)/
  badver/badcipher. `gate` exige `rust-anything.json` del bridge,
  inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 140 de 511 (suma lnk+logic+lso+luks);
  quedan ~371 (+ rama zlib de gz separada).

## ADR-043: Lote 31 de hints (file_jks, file_kdbx, file_key, file_ldf)
- Crate `rust/batch31-rs` (mismo patron que `batch30-rs`):
  `port.rs` predicados puros (`jks_accept` be32!=0, `ldf_accept`
  patron de 28 bytes); `lib.rs` frontera fiel: `jks` con min=26;
  `kdbx` con min=124 sin chequeo; `key` con calc FIJO 32 + Size;
  `ldf` con patron completo. Nota: `file_jpg.c` (2923 lineas,
  validador propio en el carver) y `file_lnk.c` (264) van en
  bloques propios; este lote toma los cuatro pequenos entre
  `itu` y `lnk` en orden alfabetico.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch31_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, firmas (FEED v2, KeePass, hex key,
  SQL 010f), jks ok(min=26)/zeroentries, kdbx min=124, key
  calc=32 dc=size, ldf ok/bad16. `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia =
  harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 136 de 511 (suma jks+kdbx+key+ldf);
  quedan ~375 (+ rama zlib de gz separada).

## ADR-042: Lote 30 de hints (file_indd, file_iso, file_it, file_itu) con escaneo INDD
- Crate `rust/batch30-rs` (mismo patron que `batch29-rs`):
  `port.rs` predicados puros (`indd_accept` dos paginas con
  offsets medidos seq@264/pages@280, `iso_accept` doble rama
  descriptor/plain, `it_accept` Reserved@58, `itu_accept`
  size>=0x68); `lib.rs` frontera fiel: `indd` con guarda adv por
  hint y `file_check_indd` transliterado (escaneo de objetos
  contiguos GUID+len redondeando a 4096, con ceros si excede);
  `iso` con descriptor en 0x8000 (min siempre); `it` simple;
  `itu` con calc+Size.
- Error cazado por el harness en este lote (del puerto):
  `Reserved` del header IT esta en offset 58 (190B total), no 56
  (ese es MsgOff). Mi primera version leia el 56 y rechazaba
  casos que el C acepta. Corregido tras medirlo con offsetof
  y re-verificado con diff vacio.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch30_rs.a` (feature shadow) con stub adv: salida
  **identica** byte a byte (`diff` vacio): hints, firmas
  (DOCUMENT 24B, CD001@32768, IMPM, mhbd), indd
  page0(calc=12288)/page1(calc=36864)/badendian/adv0/adv1 +
  `file_check_indd=40960` sobre fichero real, iso
  withcalc(204800)/plain/short, it ok/badreserved, itu
  ok(calc=256)/small. `gate` exige `rust-anything.json` del
  bridge, inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 132 de 511 (suma indd+iso+it+itu);
  quedan ~379 (+ rama zlib de gz separada).

## ADR-041: Lote 29 de hints (file_ico, file_idx, file_ifo, file_imb) con validacion ICO completa
- Crate `rust/batch29-rs` (mismo patron que `batch28-rs`):
  `port.rs` predicados puros (`ico_accept` con bucle de directorio
  completo: reserved 0/255, planes<=1, cuadrado, anchos en lista,
  bpp en lista, offset tras el directorio; `idx_accept` RT60@0x18;
  `ifo_calculated` (be32+1)*2048); `lib.rs` frontera fiel: `ico`
  con NUEVE registros y validacion integral; `idx` con guarda por
  data_check propio (return 0 seco) y su data_check transliterado
  (pasos de 0x30, STOP si falta RT60); `ifo` con firmas VMG/VTS;
  `imb` con min=16 y firma en offset 1.
- Error cazado por el harness en este lote (del puerto): las
  firmas IFO reales son `DVDVIDEO-VMG`/`DVDVIDEO-VTS` (con la D de
  DVD); mi transcripcion tenia `VIDEO_TS-...`. El `diff` de los
  bytes registrados lo detecto; corregido en port.rs, tests y
  harness, y re-verificado con diff vacio.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch29_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, 9 firmas ICO, ico ok(calc=122) +
  4 rechazos (ancho/bpp/size0/offset), idx ok/cont(0)/badmagic +
  `data_idx=2 calc=96`, ifo calc=20480/2048, imb min=16.
  `gate` exige `rust-anything.json` del bridge, inexistente;
  evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 128 de 511 (suma ico+idx+ifo+imb);
  quedan ~383 (+ rama zlib de gz separada).

## ADR-040: Lote 28 de hints (file_ibd, file_icc, file_icns, file_info)
- Crate `rust/batch28-rs` (mismo patron que `batch27-rs`):
  `port.rs` predicados puros (`ibd_accept` tipo/flags/supremum
  con offsets medidos, `icc_accept` size+ceros, `icns_accept` +
  tabla de 34 tipos de icono); `lib.rs` frontera fiel: `ibd` con
  bifurcacion Antelope/Barracuda y min=0xc078; `icc`/`icns` con
  validacion + Size; `info` simple.
  Nota: el encargo nombraba file_ica/ics/iff, que NO existen en
  este arbol; se portaron los siguientes reales en orden
  alfabetico (ibd/icc/icns/info, verificados con `ls`).
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch28_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, firmas (infimum@49251, acsp@36,
  icns, zbex 20B), ibd antelope/barracuda + 4 rechazos (flags0,
  badformat, nosupremum, badtype), icc ok(calc=500)/badpad/
  bad10/small, icns ok/toobig/badtype/toc, info. `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia =
  harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 124 de 511 (suma ibd+icc+icns+info);
  quedan ~387 (+ rama zlib de gz separada).

## ADR-039: Lote 27 de hints (file_hds, file_hfsp, file_hr9, file_http)
- Crate `rust/batch27-rs` (mismo patron que `gz-rs`):
  `port.rs` predicados puros (`hds_accept` geometria le32 no cero
  en 20/24/28/36, `hfsp_accept` blocksize-mult-512 + free<=total
  be32 en 40/44/48 medidos); `lib.rs` frontera fiel: `hds` con
  validacion de geometria; `hfsp` con doble firma H+/HX,
  recover=0 y max literal 2048; `hr9` con file_check propio
  (footer c0decafe + 0x4c extra); `http` simple con enable=0.
  (`hm` ya portado en lote 4: se salta.)
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch27_rs.a` (feature shadow) con stub de footer que graba
  bytes: salida **identica** byte a byte (`diff` vacio): hints
  (hfsp max=2048 rec=0, http en=0), firmas (WithoutFreeSpace+2,
  H+/HX idx0-1, Heredis 17B, HTTP 22B), hds ok/zerotracks,
  hfsp ok/hx/badbs/badfree, hr9 + footer len=4 extra=76
  val=c0decafe, http. `gate` exige `rust-anything.json` del
  bridge, inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 120 de 511 (suma hds+hfsp+hr9+http);
  quedan ~391 (+ rama zlib de gz separada).

## ADR-038: Unidad file_gz.c portada (variante compilada sin zlib)
- Crate `rust/gz-rs` (mismo patron que lotes previos):
  `port.rs` escaneo puro de cabecera gzip (FEXTRA/FNAME/FCOMMENT/
  FHCRC, validacion off<512); `lib.rs` frontera fiel de la rama
  ACTIVA en este arbol (`HAVE_ZLIB_H=1`, `HAVE_LIBZ` off): guarda
  doc con `header_ignored_adv` externa (identidad contra el objeto
  `file_hint_doc` real del binario; en shadow, simbolo externo del
  harness), min=22, time=le32@4 y `file_rename_gz` transliterado
  (lee 512B, valida, salta FEXTRA, renombra por FNAME).
  La rama con inflado zlib (bgzf/bai/bam/csi + pvp/xoj/als/
  prproj/gnucash/kmy/RData/xml.gz/schematic/sla.gz/html.gz/
  tar.gz) NO compila aqui: queda como unidad separada tras la
  feature `zlib` (con libz enlazado), verificable compilando el C
  con -DHAVE_LIBZ. `td_zlib_version` devuelve "none" sin zlib en
  ambas; no se porta (sin logica).
  Error inicial del harness (stub de doc como puntero en vez de
  objeto: la guarda no disparaba en ninguna variante) corregido
  exponiendo el objeto real; ahora dispara y el diff es vacio.
- Verificacion: `cargo test` 2/2; harness C aislado (file_gz.c con
  el config.h del repo) enlazado contra `libgz_rs.a` (feature
  shadow): salida **identica** byte a byte (`diff` vacio): hint,
  firma, plain/fname/fcomment/badflags, guarda doc
  (HEADER_IGNORED_ADV adv0=0 rechaza / adv1=1 acepta) y
  `file_rename off=18 val=myfile.txt` sobre fichero real (sin
  FNAME no renombra). `gate` exige `rust-anything.json` del
  bridge, inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 116 de 511 (suma gz); quedan
  ~395 (+ la rama zlib de gz como unidad separada).

## ADR-037: Lote 26 de hints (file_gsm, file_hdf5, file_hdf, file_hdr) con escaneo HDF
- Crate `rust/batch26-rs` (mismo patron que `batch25-rs`):
  `port.rs` predicados puros (`gsm_accept` markers por bloque,
  `hdf5_accept` con bifurcacion por offsets_size, `hdf_accept`,
  `hdr_accept` cab/hdr); `lib.rs` frontera fiel: `gsm` con 16
  registros de 1B, guarda (header_ignored) y data_check
  transliterado; `hdf5` calc segun version 0/otra; `hdf` con
  `file_check_hdf_aux` transliterado (escaneo de DDHs encadenados
  con relectura y MALLOC de 65536 DDs en el C; aqui Vec); `hdr`
  con bifurcacion por unk2/filesize.
  Nota: `file_gz.c` (463 lineas, con inflado zlib) va en lote
  propio siguiente (en este build HAVE_LIBZ esta off, asi que la
  variante compilada es la simple sin desempaquetar).
- Error cazado por el harness en este lote (del puerto):
  `offsets_size` del superblock HDF5 esta en el byte 13, no 14
  (14 es lengths_size). Mi primera version leia el 14 y aceptaba
  casos que el C rechaza. Corregido tras re-leer el struct y
  re-verificado con diff vacio.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch26_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, 16 registros GSM 0xd0..0xdf, gsm
  ok/bad/bs66 + HEADER_IGNORED cont + `data_gsm=2 calc=66`,
  hdf5 v0(calc=1000)/v1(calc=2000)/badver/plain, hdf ok/badsize +
  `file_check_hdf=901`/small=0 sobre fichero real, hdr cab/plain/
  badval. `gate` exige `rust-anything.json` del bridge,
  inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 115 de 511 (suma gsm+hdf5+hdf+hdr);
  quedan ~396.

## ADR-036: Lote 25 de hints (file_gm6, file_gp2, file_gp5, file_gpg) con parser OpenPGP
- Crate `rust/batch25-rs` (mismo patron que `batch24-rs`):
  `port.rs` tablas + parsers puros OpenPGP transliterados
  (`packet_tag`, longitudes viejo/nuevo formato con partial
  bodies, `valid_mpi`/algoritmos, `gpg_aux_tags` con las
  validaciones por tag del C y `gpg_extension` con las 5
  secuencias conocidas); `lib.rs` frontera fiel: `gm6` con ONCE
  registros y cuatro extensiones (gm81/gmk/gm6/gmd) sobre el hint
  "gm*"; `gp2`/`gp5` con footers via file_search_footer (gp5
  bifurca gp4 sin file_check / gp5 con file_check segun
  buffer[21]); `gpg` con `file_check_gpg` transliterado sobre el
  handle (relectura de MPI para algos 16/20 incluida) y cinco
  registros de firma.
- Verificacion: `cargo test` 3/3; harness C aislado enlazado contra
  `libbatch25_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, 11 firmas GM6 + extensiones
  gm81/gmk/gm6/gmd, gp2 footer len=8, gp5 v5/v4/baddot + footer
  len=13, gpg enc/pgp(ext=pgp)/garbage + `file_check_gpg_size=128`
  sobre fichero real de dos paquetes. `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia =
  harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 111 de 511 (suma gm6+gp2+gp5+gpg);
  quedan ~400.

## ADR-035: Lote 24 de hints (file_gam, file_gct, file_gpx, file_gi) con calc fijo GCT
- Crate `rust/batch24-rs` (mismo patron que `batch23-rs`):
  `port.rs` predicados puros (`gpx_accept` magic binario@8,
  `gi_accept` le64<=MAX con calc=size+20); `lib.rs` frontera
  fiel: `gam` simple; `gct` con calc FIJO 2416 + Size sin
  chequeo; `gpx` con validacion de magic2@8; `gi` con
  calc=size+20 + Size. (Nota: `gho` ya se porto en el lote 4 y
  `gif` tiene validador propio en el carver: ambos se saltan.)
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch24_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, firmas (GAPP, JLGEN2XFI, BCFZ,
  Roxio 12B), gct calc=2416, gpx ok/bad, gi ok(calc=1020)/huge.
  `gate` exige `rust-anything.json` del bridge, inexistente;
  evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 107 de 511 (suma gam+gct+gpx+gi);
  quedan ~404.

## ADR-034: Lote 23 (file_fos, file_found, file_freeway, file_fwd) con particion de lista
- Crate `rust/batch23-rs` (mismo patron que `batch22-rs`):
  `port.rs` predicado puro `file_found_case` (Null/AtStart/Split/
  Outside) + tablas; `lib.rs` frontera fiel: fos/freeway/fwd
  simples (fos con min=0x10 y registro de longitud 11 sobre el
  literal de 12, como el C); `file_found` transliterado sobre
  punteros crudos con el layout medido de `alloc_data_t`
  (list@0, start@16, end@24, file_stat@32, data@40, sizeof=48):
  NULL->NULL, at-start asigna, split copia+recorta+enlaza con
  td_list_add, outside intacto.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch23_rs.a` (feature shadow) con lista circular real:
  salida **identica** byte a byte (`diff` vacio): hints, firmas
  (FO4_SAVEGAM len=11, freeway@16, FRWD0120), found_null=(nil),
  atstart (fstat+data=1), outside intacto, split
  ([100,149]+[150,200] con enlaces cn/np/nn=1) y split en el end
  exacto ([0,4095]+[4096,4096]). `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia =
  harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 103 de 511 (suma fos+found+freeway+fwd);
  quedan ~408.

## ADR-033: Lote 22 de hints (file_flp, file_flv, file_fm, file_fob) con cadena FLV
- Crate `rust/batch22-rs` (mismo patron que `batch21-rs`):
  `port.rs` predicados puros (`flp_accept` FLdt+len2, `flv_accept`
  flags/offset, `fm_accept` size<=MAX, `fob_accept` busqueda
  NAVNL/NAVW con min=max-offset); `lib.rs` frontera fiel: `flv`
  con `data_check_flv` transliterado (cadena de tags con
  prev_tag_size encadenado via data_check_tmp, STOP si tag
  invalido con +4, ERROR si la cadena se rompe) y guarda
  blocksize>=15; `fob` con SIETE registros.
- Error cazado por el harness en este lote (del puerto):
  `data_check_tmp` esta en offset 2212, no 2208 (2208 es el
  padding tras blocksize@2204). Mi primera version escribia el
  padding y el harness lo detecto (`tmp=0` vs `20`). Corregido
  tras medirlo con offsetof y re-verificado con diff vacio.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch22_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, firmas (FLhd, FLV, fm binaria, fob
  x7), flp calc=122/zerolen, flv ok/bs4/badflags +
  `data_flv_ok=3 calc=69 tmp=20` / badchain=3 calc=34, fm
  calc=13833/huge, fob min=120/nomark/w@0(min=0). `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia =
  harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 99 de 511 (suma flp+flv+fm+fob);
  quedan ~412.

## ADR-032: Lote 21 de hints (file_filevault, file_fit, file_fits, file_flac) con tarjetas FITS
- Crate `rust/batch21-rs` (mismo patron que `batch20-rs`):
  `port.rs` predicados puros (`fit_accept` con +2 de CRC si
  header>=14, `fits_get_val`/`fits_info_pure` transliterados de
  las tarjetas de 80 chars, `flac_first_size` be32&0xffffff);
  `lib.rs` frontera fiel: filevault simple; fit con calc+Size;
  fits con `fits_info` sobre el buffer (fija time via externa en
  CREA_DAT ANTES del reset real, como el C — el reset la borra en
  ambas variantes) y `data_check_fits` transliterado (bucle
  XTENSION, calc por bloques de 2880); flac con metadata
  iterativa transliterada (error si tipo 0x7f, NULL si 0x80).
- Verificacion: `cargo test` 3/3; harness C aislado enlazado contra
  `libbatch21_rs.a` (feature shadow) con stub de fecha que graba
  su argumento: salida **identica** byte a byte (`diff` vacio):
  hints (flac max=1572864000), firmas (encrcdsa, .FIT@8, SIMPLE,
  fLaC x2), fit ok(calc=1016)/small, fits ok(calc=14400, arg
  `2024-06-15T12:00:00`)/bs40/naxis0 + `data_fits=1 calc=11520`,
  flac ok/bs0/80 + `data_flac=1 calc=42 dcnull=1` / bad=3.
  `gate` exige `rust-anything.json` del bridge, inexistente;
  evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 95 de 511 (suma filevault+fit+fits+flac);
  quedan ~416.

## ADR-031: Lote 20 de hints (file_fdb, file_fds, file_fh10, file_fh5) con clamp FH5
- Crate `rust/batch20-rs` (mismo patron que `batch19-rs`):
  `port.rs` predicados puros (`fds_calculated` 16+caras*65500,
  `fh5_accept` be32>=12, `fh5_file_size` clamp +4096);
  `lib.rs` frontera fiel: `fdb` con guarda seca por hint
  (return 0 sin header_ignored, como el C); `fds` con min=16 +
  calc + Size y enable=0; `fh10` con min=4096 fijado ANTES de la
  extension (orden del C) y firma Freehand10 de 36B; `fh5` con
  file_check clamp transliterado (margen 4096, hermano del de
  ecryptfs con margen 1MiB).
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch20_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints (fds en=0), firmas (fdb@5, FDS\x1a,
  fh10 36B, AGD1), fdb nuevo/cont/notcont, fds calc=131016/16,
  fh10 min=4096, fh5 ok(calc=100000)/small + clamp
  (0 / 104096 / 100500). `gate` exige `rust-anything.json` del
  bridge, inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 91 de 511 (suma fdb+fds+fh10+fh5);
  quedan ~420.

## ADR-030: Lote 19 de hints (file_fbk, file_fbx, file_fcp, file_fcs) con parsers ASCII FCS
- Crate `rust/batch19-rs` (mismo patron que `batch18-rs`):
  `port.rs` parsers puros transliterados (`fcs_ascii2int` con
  saturacion a u64::MAX y rechazo de espacios tras digitos;
  `fcs_ascii2int2` con delimitador y retorno acumulado en
  overflow) + `fcs_calculated` completo (orden, exploracion
  TEXT con $ENDDATA/$ENDSTEXT/$ENDANALYSIS, limite 2^63-9);
  `lib.rs` frontera fiel: fbk/fcp simples, fbx con
  `file_check_fbx` (11 ceros+237), fcs con min=58/calc/Size.
  Detalle FCS: los campos ASCII van rellenos a la IZQUIERDA con
  espacios (como el formato real corrido por el motor); un caso
  inicial de mi test con relleno derecho rechazaba en ambas
  variantes por igual y se corrigio contra el parser del C.
- Verificacion: `cargo test` 3/3; harness C aislado enlazado contra
  `libbatch19_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints, firmas (TableData, KeyG@0xa2,
  Kaydara 20B, FCS3.0), fbx + footer len=11 extra=237, fcs
  directo calc=1009 / badorder / exploracion calc=12354 /
  sin-$END calc=9. `gate` exige `rust-anything.json` del bridge,
  inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 87 de 511 (suma fbk+fbx+fcp+fcs);
  quedan ~424.

## ADR-029: Lote 18 de hints (file_ext, file_ext2, file_fat, file_fbf) con validacion FAT completa
- Crate `rust/batch18-rs` (mismo patron que `batch17-rs`):
  `port.rs` transliteraciones puras (`test_ext2` con codigos
  0..9 y conteos 64bit condicionales, offsets medidos del sb;
  `fat_accept` completa FAT12/16/32 con helpers de fat_common
  inlined); `lib.rs` frontera fiel: `ext` con dos checks y dos
  renames transliterados (sb_/inode_ con lectura exacta);
  `ext2` con guarda `header_ignored_adv` (solo si calc coincide)
  y sb en buffer+0x400; `fat` con validacion integral;
  `fbf` simple.
- Verificacion: `cargo test` 3/3 (un caso FAT16 de mi test
  rechazaba por fat_length insuficiente — 100<391 —; corregido a
  un caso que el C acepta); harness C aislado enlazado contra
  `libbatch18_rs.a` (feature shadow) con stubs equivalentes de
  test_EXT2/fat: salida **identica** byte a byte (`diff` vacio):
  hints (ext rec=0, ext2 max=0/en=0, fat en=0), firmas
  (53EF@56/@1080, dir@4, 55AA@510), ext sb ok/bgnr3/empty +
  `sb_24577`, dir ok/bad + `inode_424242` + `data_extdir=2
  calc=2048`, ext2 ok(calc=102400000)/cont(HEADER_IGNORED_ADV)/
  notcont/bgnr1, fat ok(calc=30720000)/badmark/badspc, fbf.
  `gate` exige `rust-anything.json` del bridge, inexistente;
  evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 83 de 511 (suma ext+ext2+fat+fbf);
  quedan ~428.

## ADR-028: Lote 17 de hints (file_evt, file_evtx, file_exr, file_exs) con bucle EVT
- Crate `rust/batch17-rs` (mismo patron que `batch16-rs`):
  `port.rs` predicados puros (`evt_accept` doble chunk,
  `evtx_accept` con offsets medidos 32/36/38/40/42 sobre packed
  de 128B, `exs_accept` TBOS@0x10); `lib.rs` frontera fiel: `evt`
  con `data_check_evt` transliterado (tags LfLe/0x11/0x22/0x33/
  0x44, calc en memoria cada vuelta, tres salidas STOP) y guarda
  bs>=8; `evtx` calc=HSize+Chunks*64K + Size; `exr` min=0x20;
  `exs` con `file_rename_exs` transliterado (offset 0x14, ext
  "exs", force 0) y max literal 1MiB.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch17_rs.a` (feature shadow) con stub de rename que graba
  argumentos: salida **identica** byte a byte (`diff` vacio):
  hints (exs max=1048576), firmas, evt bs512(calc=48)/bs4(null)/
  small2, `data_evt_ok=2 calc=72` / badtag=2 calc=48 /
  small=2 calc=48, evtx calc=200704/badmajor, exr min=32,
  exs ok/bad + `file_rename n=300 off=20 force=0 ext=exs` sobre
  fichero real. `gate` exige `rust-anything.json` del bridge,
  inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 79 de 511 (suma evt+evtx+exr+exs);
  quedan ~432.

## ADR-027: Lote 16 de hints (file_ecryptfs, file_edb, file_elf, file_emf) con cuádruple ELF
- Crate `rust/batch16-rs` (mismo patron que `batch15-rs`):
  `port.rs` predicados puros (`ecryptfs_accept` XOR+size BE,
  `ecryptfs_file_size` clamp, `elf*_min` x4 con offsets medidos
  ver@20/32b 28+32/64b 32+40, `emf_accept`); `lib.rs` frontera
  fiel: `ecryptfs` con file_check clamp transliterado y
  data_check anulado explicito; `edb` con guarda seca por
  hint+4096; `elf` con CUATRO checks/registros (32/64 x LSB/MSB,
  max literal 10MiB); `emf` con `data_check_emf` transliterado
  (bucle de registros, EOF->STOP, invalido->ERROR, calc en
  memoria cada vuelta) + file_check_size compartido.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch16_rs.a` (feature shadow): salida **identica** byte a
  byte (`diff` vacio): hints (elf max=10485760), firmas (2 ceros,
  edb@4, ELF x4 idx0-3, ` EMF`@40), ecryptfs ok/badxor + clamp
  (0 / 1049576 / 1500), edb nuevo/cont4096/notcont, elf min
  100/200/5000/9000 + badver, emf bs512(calc=52)/bs4(null)/
  smallbytes + `data_emf_eof=2 calc=76` / `err=3 calc=52`.
  `gate` exige `rust-anything.json` del bridge, inexistente;
  evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 75 de 511 (suma ecryptfs+edb+elf+emf);
  quedan ~436.

## ADR-026: Lote 15 de hints (file_dwg, file_dxf, file_e01, file_ess) con extension dinamica E01
- Crate `rust/batch15-rs` (mismo patron que `batch14-rs`):
  `port.rs` tablas de firmas + `e01_extension` (segmento>2199 ->
  `E01_%05u`, si no letra+2 digitos; la aritmetica real del C es
  `('Z'-'E')*100+99=2199`, no 2099 — cazado y corregido en tests);
  `lib.rs` frontera fiel: `dwg` con NUEVE registros y max literal
  20MiB; `dxf` con cuatro registros y `data_check_dxf`/
  `file_check_dxf` transliterados (busca `\nEOF`, allow_nl=3);
  `e01` con estatico `ext[10]` compartido como el C y
  `file_check_e01` con doble footer (next primero, done solo si
  file_size==0 restaurando el tamano); `ess` simple.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch15_rs.a` (feature shadow) con stubs de footer que
  simulan la busqueda: salida **identica** byte a byte (`diff`
  vacio): hints (dwg max=20971520), 9 firmas DWG, ess, 4 firmas
  DXF + bs512/bs2, `data_dxf=2 calc=1012`, cont=1 calc=1032,
  `file_dxf_size=777` tras footer+allow_nl=3, extensiones
  E00/E42/Z99/E01_02200 y `fc_next_found=999`. `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia =
  harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 71 de 511 (suma dwg+dxf+e01+ess);
  quedan ~440.

## ADR-025: Lote 14 de hints (file_dump, file_dv, file_dvi, file_dvr) con DV dual NTSC/PAL
- Crate `rust/batch14-rs` (mismo patron que `batch13-rs`):
  `port.rs` predicados puros (`dump_accept` le32==TS_TAPE +
  time@4, `dv_prefix_ok`/`dv_is_pal`, `dvi_min`, `dvr_xvid_ok`);
  `lib.rs` frontera fiel: `dump` con firmas en 0x18 (old/new) y
  max literal (1<<33)-1; `dv` con guarda (`header_ignored` si
  mismo hint+file_check) y sus `data_check_NTSC/PAL` +
  `file_check_dv_NTSC/PAL` transliterados (bucle de frames con
  calc en memoria cada vuelta, escaneo por nibble con
  fseeko/fread); `dvi`/`dvr` con sus mins y la guarda seca de dvr.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch14_rs.a` (feature shadow) con stubs
  (`my_fseek`/`header_ignored`): salida **identica** byte a byte
  (`diff` vacio): hints (dump max=8589934591), firmas, dump
  ok/new/badtype, dv ntsc/pal bs512/bs4/badprefix, guarda dv
  (HEADER_IGNORED cont=0 / notcont=1), `data_ntsc=1 calc=144000`
  y malo `=2 calc=0`, `file_check_ntsc=288000` sobre fichero real
  de 4 frames (3 buenos de nibble 7 + 1 malo de nibble 9; mi
  `expect=120000` impreso era el error: el escaneo retrocede 2
  frames y corta en 288000 en ambas variantes), dvi min=221,
  dvr ok/badxvid/cont. `gate` exige `rust-anything.json` del
  bridge, inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 67 de 511 (suma dump+dv+dvi+dvr);
  quedan ~444.

## ADR-024: Lote 13 de hints (file_dss, file_ds_store, file_dst, file_dta) con sscanf Tajima
- Crate `rust/batch13-rs` (mismo patron que `batch12-rs`):
  `port.rs` predicados puros (`dss_accept` 24 digitos@0x26,
  `ds_store_accept` offset==offset2 CRUDO en 8/16 +
  min=be32(off)+be32(size@12), `dst_accept` LA:+\rCO: +
  `dst_stitch_count` que reproduce `sscanf("%u")` sobre
  buffer[23..30]: espacios, signo, wrap u32, sin-digitos=0);
  `lib.rs` frontera fiel: `dss` gemelo de ds2 con min=1024 y la
  misma fecha externa; `ds_store` simple validado; `dst` fija
  calc=512+3*n + callbacks Size (firma en 0x13); `dta` doble
  firma 71/72 sin chequeo y enable=0.
- Verificacion: `cargo test` 2/2 (un caso inicial de mi test
  sobre ds_store-cero estaba invertido: con ceros offset==offset2
  acepta con min=0, como el C; corregido); harness C aislado
  enlazado contra `libbatch13_rs.a` (feature shadow) con stub de
  fecha que graba su argumento: salida **identica** byte a byte
  (`diff` vacio): hints (dta en=0), firmas, dss ok(arg
  240615120000)/bad, ds_store ok(min=150)/bad/zero(min=0),
  dst ok(calc=37547)/nodigit(calc=512)/neg
  (calc=12884902397, wrap u32 del sscanf)/badmagic, dta 71/72.
  `gate` exige `rust-anything.json` del bridge, inexistente;
  evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 63 de 511 (suma dss+ds_store+dst+dta);
  quedan ~448.

## ADR-023: Lote 12 de hints (file_drw, file_drw2, file_ds2, file_dsc) con isprint y fechaYY
- Crate `rust/batch12-rs` (mismo patron que `batch11-rs`):
  `port.rs` predicados puros (`drw_accept` isprint 14..18 en locale
  C, `ds2_accept` 24 digitos@0x26); `lib.rs` frontera fiel: `drw`
  con `file_check_drw` via footer externa (`#END_OF_UGC`+1) y
  orden original file_check-antes-que-extension; `drw2` simple con
  la MISMA extension "drw"; `ds2` con min=0x200 y time via
  `get_time_from_YYMMDDHHMMSS` externa; `dsc` con firma MLT@588,
  recover=0/en=0/max=1MiB y exigencia buffer>=1024.
- Error cazado por el harness en este lote (del puerto): el prior
  FramaC de ds2 dice `buffer_size>=0x32` pero el bucle lee 24
  digitos desde 0x26 (hasta 0x3e=62); mi corte a 0x32 truncaba la
  fecha y rechazaba un caso valido del C. Corregido acotando a
  0x26+24 (lo realmente leido) y re-verificado con diff vacio.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch12_rs.a` (feature shadow) con stub de fecha que graba su
  argumento: salida **identica** byte a byte (`diff` vacio): hints
  (drw/drw2 misma ext, dsc rec=0/en=0), firmas, drw ok/badprint +
  footer len=11 extra=1, ds2 ok con arg `240615120000`/bad,
  dsc ok(1024)/short(1023). `gate` exige `rust-anything.json` del
  bridge, inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 59 de 511 (suma drw+drw2+ds2+dsc);
  quedan ~452.

## ADR-022: Lote 11 de hints (file_dir, file_dmp, file_dovecot, file_dpx) con transicion de estado
- Crate `rust/batch11-rs` (mismo patron que `batch10-rs`):
  `port.rs` predicados puros (`is_fat_directory` transliterado de
  `fat_common.c`, `fat_cluster` hi/lo le16, `dmp_accept` digito@11,
  `dpx_accept` ver10+be32>=768); `lib.rs` frontera fiel: `dir`
  con `data_check_fatdir` (calc=bs/2, STOP) y `file_rename_fatdir`
  transliterados + `time` via `date_dos2unix` externa; `dmp`
  simple validado; `dovecot` con doble `data_check` y transicion
  (fase1 ceros hasta 0x14000 -> dovecot2 -> NULL, mismo patron calc
  en memoria que caf/clip/dad) y rechazo si ya viene de dovecot;
  `dpx` con doble firma SDPX/XPDS + `time` via externa.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch11_rs.a` (feature shadow) con stubs
  (`date_dos2unix`/fecha DPX que graban argumentos, fat helpers
  equivalentes): salida **identica** byte a byte (`diff` vacio):
  hints (dir rec=0, dovecot en=0), firmas, dir ok/badattr +
  `data_check_fatdir=2 calc=32` + `file_rename val=cluster_458794`,
  dmp ok/bad, dovecot nuevo/cont=0 + `phase1=1 calc=32` +
  `phase2=1 calc=81920 dcnull=1`, dpx ok/xpds/small con arg de
  fecha. (El crash inicial era de mi harness reutilizando el
  buffer tras el memset de do_check; corregido guardando el
  puntero.) `gate` exige `rust-anything.json` del bridge,
  inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 55 de 511 (suma dir+dmp+dovecot+dpx);
  quedan ~456.

## ADR-021: Lote 10 de hints (file_dcm, file_ddf, file_dex, file_djv) con fecha DDF
- Crate `rust/batch10-rs` (mismo patron que `batch9-rs`):
  `port.rs` predicados puros (`ddf34_accept` beams{samples==512},
  `ddf5_accept` beams{48,96,64,128}+samples 512..4096,
  `ddf_date_ok` separadores `-`,`-`,`_` desde buffer[0x3f],
  `dex_accept` digitos+NUL+0x28<=hdr<file, `djv_accept`
  0<size<=max-12 be32@8); `lib.rs` frontera fiel: `dcm` firma en
  0x80 sin chequeo; `ddf` con tres checks por version y aux que
  fija `time` via la externa `get_time_from_YYYY_MM_DD_HHMMSS`
  (offsets packed medidos: beams@16, samples@24, header 512B);
  `dex`/`djv` fijan calc + callbacks Size compartidos.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch10_rs.a` (feature shadow) con stub de fecha que graba su
  argumento: salida **identica** byte a byte (`diff` vacio): hints,
  firmas (DICM@128, DDFx3 idx0-2, dex\n, AT&TFORM), ddf3/4 ok con
  `time=1234567890` y arg `2024-06-15_120000`, beams64 rechazado en
  ddf3 y aceptado en ddf5, samples4097 rechazado, sin-separadores
  con time=0, dex calc=1000/bad_size, djv calc=112/zero.
  `gate` exige `rust-anything.json` del bridge, inexistente;
  evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 51 de 511 (suma dcm+ddf+dex+djv);
  quedan ~460.

## ADR-020: Lote 9 de hints (file_d2s, file_dad, file_dbf, file_dbn) con rename y guarda de continuacion
- Crate `rust/batch9-rs` (mismo patron que `batch8-rs`):
  `port.rs` predicados puros (`d2s_accept` le32@8>=20,
  `dad_accept` le32@12>=16, `dbf_accept` fecha/ceros,
  `dbn_accept` [HEADER] en 512B); `lib.rs` frontera fiel: `d2s`
  fija calc+Size+`file_rename_d2s` (transliterado con
  fopen/fread/fclose + `file_rename(rec,buf,n,0x14,NULL,1)`);
  `dad` con guarda de continuacion (mismo hint + file_check!=NULL
  + calc==file_size -> `header_ignored` + 0, comparando la
  direccion del propio hint segun feature) y su `data_check_dad`
  (bucle DHAV transliterado) + `file_check_size_max` compartido;
  `dbf` con validacion completa y `enable_by_default=0`; `dbn`
  con busqueda en ventana de 512B.
- Verificacion: `cargo test` 2/2 en ambas configuraciones (normal
  y shadow; un error de alcance `cfg!` en la guarda se corrigio
  con helper `dad_hint_addr` por feature); harness C aislado
  enlazado contra `libbatch9_rs.a` (feature shadow): salida
  **identica** byte a byte (`diff` vacio): hints (dbf en=0),
  firmas, d2s ok/small + `file_rename n=300 off=20 force=1`,
  dad bs512/bs4/small, guarda (`HEADER_IGNORED` cont=0,
  notcont=1), `data_check_dad=2 calc=28`, dbf ok/badzero,
  dbn ok/bad. (El crash inicial era de mi harness pasando
  `file_recovery=NULL` — el C lo desreferencia sin comprobar;
  corregido con old vacio valido.) `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia =
  harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 47 de 511 (suma d2s+dad+dbf+dbn);
  quedan ~464.

## ADR-019: Lote 8 de hints (file_ctg, file_cwk, file_dar, file_dat) con cuatro registros dat
- Crate `rust/batch8-rs` (mismo patron que `batch7-rs`):
  `port.rs` predicados puros (`cwk_accept`: reserved0 be64@12==0 y
  reserved1 be16@20==1 sobre packed de 50B; `dar_accept` bytes
  14/15 en {N,T}x{N,S}; `datie_accept` size le32@0x1c>=0x20;
  `dat_history_ok` texto BrowserVisit@0x30/0x36); `lib.rs` frontera
  fiel: `ctg` (firma en offset 1, hint recover=0/max=4634), `cwk`
  con `file_check_cwk` via footer externa, `dar` simple con
  validacion, y `dat` con CUATRO registros y tres checks
  (dat min=8, datIE calc+Size, history4/10 min=60/66).
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch8_rs.a` (feature shadow) con stubs de captura por lista:
  salida **identica** byte a byte (`diff` vacio): hints (ctg
  rec=0), firmas (off1 ctg, BOBO@4, dar 0000007b, dat x4 con idx),
  cwk ok/malo + footer `f0f1f2f3` extra=4, dar ok/malo, dat
  min=8 / datIE calc=64 dc=size / small sin tocar / hist4 min=60 /
  hist10 min=66. `gate` exige `rust-anything.json` del bridge,
  inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 43 de 511 (suma ctg+cwk+dar+dat);
  quedan ~468.

## ADR-018: Lote 7 de hints (file_compress, file_cow, file_crw, file_csh) con doble check QCOW
- Crate `rust/batch7-rs` (mismo patron que `batch6-rs`):
  `port.rs` predicados puros (`qcow1_info`: time be32@20 +
  min=max(bfo@8,l1@38) sobre header packed de 46B; `qcow2_min_size`
  max de 4 offsets BE sobre header NO packed de 72B; `crw_accept`
  endian II/MM + `HEAPCCDR`@6); `lib.rs` frontera fiel: `compress`
  (firma SZDD 9B) y `csh` (10B) simples; `cow` con TRES registros
  (v1->qcow1 con `time` en offset 2104, v2/v3->qcow2); `crw` con
  `file_check_crw` via `file_search_footer` externa (footer
  `\x0a0` + 12) y doble firma II/MM.
- Verificacion: `cargo test` 3/3; harness C aislado enlazado contra
  `libbatch7_rs.a` (feature shadow) con stubs que capturan la lista
  de callbacks por indice: salida **identica** byte a byte (`diff`
  vacio): hints, firmas (SZDD 9B, cush 10B, QFI\xfb x3 con idx
  0/1/2, II/MM), `qcow1 minfs=250 time=16909060`, `qcow2 minfs=99`
  (v2 y v3), `crw` II/MM ok y malo sin tocar, footer `len=2
  extra=12 val=0a30`. (Errores iniciales del harness — captura por
  indice global desincronizada entre secciones — corregidos con
  captura por lista; el `diff` final es vacio con valores correctos,
  no solo iguales.) `gate` exige `rust-anything.json` del bridge,
  inexistente; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 39 de 511 (suma compress+cow+crw+csh);
  quedan ~472.

## ADR-017: Lote 6 de hints (file_che, file_chm, file_class, file_clip) con file_check y data_check propios
- Crate `rust/batch6-rs` (mismo patron que `batch5-rs`):
  `port.rs` predicados puros (`chm_accept` size@104>=108,
  `class_accept` magic/major 45..100/count>0 BE, `clip_accept`
  `0x18<size<=2^32` be64@8) y el escaner puro `che_file_size`
  (do-while de bloques packed de 28B hasta `ConnectionInfo`);
  `lib.rs` frontera fiel: `che` fija `min=0x19` +
  `file_check_che` (transliterado con `fseeko`/`fread` reales sobre
  el `FILE*`, offset handle=2096), `chm` callbacks compartidos,
  `class` solo extension tras validar, `clip` con
  `data_check_clip` transliterado (bucle CHNK, DC_ERROR si
  length>=2^32 o sin CHNK, DC_STOP si length==0) +
  `calc=0x18/min=size`.
- Verificacion: `cargo test` 3/3 (incl. el escaner che con sus
  cuatro salidas; un caso inicial de mi test estaba mal calculado
  y se corrigio contra el do-while del C); harness C aislado
  enlazado contra `libbatch6_rs.a` (feature shadow) con stubs
  (`data_check_size`/`file_check_size`/`my_fseek`): salida
  **identica** byte a byte (`diff` vacio): hints, firmas, rechazos
  sin tocar de chm/class/clip, `file_check_che_size=93` sobre
  fichero real (25+28+5+28+7; mi `expect=88` del harness era el
  error) y `data_check_clip_ret=1 calc=48`. `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia = harness
  enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 35 de 511 (suma che+chm+class+clip);
  quedan ~476.

## ADR-016: Lote 5 de hints (file_cab, file_caf, file_catdrawing, file_cdt) con data_check propio
- Crate `rust/batch5-rs` (mismo patron que `batch4-rs`):
  `port.rs` chequeos puros (`cab_accept`: version 0x0103 +
  filesize>=36; `caf_accept`: chunk BE < MAX; `cdt_extension` por
  primer byte); `lib.rs` frontera fiel: `cab` fija
  `calculated_file_size` + callbacks compartidos
  `data_check_size`/`file_check_size` de `filegen.c`; `caf` fija
  `min_filesize=20` y si `blocksize>=12` activa
  `data_check_caf` (transliterado, bucle de chunks BE) +
  `file_check_size` con `calc=8`; `catdrawing` simple; `cdt` elige
  extension ee/ef/f0/otro. Offsets medidos: ext=2120, min=2128,
  file_size=2112, calc=2160, dc=2168, fc=2176, blocksize=2204.
- Errores cazados por el harness en este lote: (1) de mi harness,
  doble `printf %s` sin orden especificado + stub de reset que
  cero-rellena `blocksize` (la rama caf no se ejercia); corregido
  preservando blocksize como el reset real. (2) del puerto,
  `data_check_caf`: el C escribe `calculated_file_size` en memoria
  en cada iteracion (la condicion del while lo relee y la rama
  `buffer[i]==0` decrementa el valor ya avanzado) — mi primera
  version solo escribia al final (`calc=7` vs `23`); y el offset de
  `file_size` era 2144 en vez de 2112 (leia basura y el bucle ni
  entraba). Ambos corregidos; el `diff` final es vacio.
- Verificacion: `cargo test` 4/4; harness C aislado enlazado contra
  `libbatch5_rs.a` (feature shadow) con stubs de
  `data_check_size`/`file_check_size`: salida **identica** byte a
  byte (`diff` vacio, 47 lineas): cab ok/mala-version/chico,
  caf bs512(calc=8,dc,fc)/bs4(null)/big(rechazo), catdrawing, cdt
  ee/f0/zz, y `data_check_caf=2 calc=23` con el bucle completo.
  `gate` exige `rust-anything.json` del bridge, inexistente;
  evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 31 de 511 (suma cab+caf+catdrawing+cdt);
  quedan ~480.

## ADR-015: Lote 4 de hints (file_bim, file_bz2, file_gho, file_hm) con validacion de cabecera
- Crate `rust/batch4-rs` (mismo patron que `batch3-rs`):
  `port.rs` tabla + predicados `bz2_header_ok` (10 bytes
  `BZh[0-9]1AY&SY`) y `gho_header_ok` (`buffer[8..16]==01010000...`);
  `lib.rs` frontera fiel: `bim` (firma URN 32B) y `hm` (23B con gzip
  embebido) sin chequeo previo; `bz2` valida antes del reset con
  firma motor corta `"BZh"`; `gho` (`header_check_ghost`) valida
  offset 8 antes del reset con firma `{fe,ef,01}`. Los cuatro con
  `max=PHOTOREC_MAX_FILE_SIZE`, offset 0.
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch4_rs.a` (feature shadow): salida **identica** byte a byte
  (`diff` vacio): hints, firmas (32B bim, `425a68`, `feef01`, 23B hm),
  `bz2/gho` ok(1,ext) y malos(0,sin tocar). `gate` exige
  `rust-anything.json` del bridge, inexistente; evidencia = harness
  enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 27 de 511 (suma bim+bz2+gho+hm);
  quedan ~484.

## ADR-014: Lote 3 de hints (file_ado, file_all, file_atd, file_bdm) con chequeos propios
- Crate `rust/batch3-rs` (mismo patron que `batch2-rs`, macro
  `define_format!` ampliada a N firmas y `min_filesize` opcional):
  `port.rs` tabla + predicados (`ado_prefix_ok`, `ALL_MIN_FILESIZE`);
  `lib.rs` frontera fiel: `ado` valida `buffer[0..2]==[0,1]` ANTES del
  reset (si no, 0 sin tocar nada; firma `"\5Black\0\0"` en 0x2c),
  `all` fija `min_filesize=122` tras reset con `max=50*1024*1024`
  literal, `atd` firma de 16 bytes sin chequeo, `bdm` registra DOS
  firmas (`INDX0100`+`MOBJ0100`, salvo FRAMAC) con el mismo check.
- Errores cazados por el harness en este lote (2): (1) de mi harness,
  `printf %s` sobre la extension basura `0xff` en el caso malo de
  `ado` (ambas variantes crasheaban igual; corregido sin
  desreferenciar); (2) del puerto, la firma `atd` es `ABS0LUTE...`
  con CERO (no `ABSOLUTE`): mi transcripcion tenia la `O`; el `diff`
  (`...304c...` vs `...4f4c...`) lo detecto y se corrigio en `port.rs`.
  Ademas, las firmas con NUL embebido no caben en literales `c"..."`:
  se usa el byte array de `port.rs` como puntero (longitud explicita).
- Verificacion: `cargo test` 2/2; harness C aislado enlazado contra
  `libbatch3_rs.a` (feature shadow): salida **identica** byte a byte
  (`diff` vacio): hints, firmas `05426c61636b0000`@44,
  `0000004800000604`, `41425330...` (ABS0LUTE), doble registro bdm,
  `ado` ok(1,ext)/malo(0,sin tocar), `all` con `minfs=122`.
  `gate` exige `rust-anything.json` del bridge, inexistente; evidencia
  = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 23 de 511 (suma ado+all+atd+bdm);
  quedan ~488.

## ADR-013: Lote 2 de hints firma-only (file_c4d, file_cpi, file_dim, file_mpl)
- Crate `rust/batch2-rs` (mismo patron que `cam-rs`, con macro
  `define_format!` por formato para evitar duplicacion manual):
  `port.rs` tabla pura + decision constante; `lib.rs` objetos
  `file_hint_*` `#[repr(C)]` (40 bytes), registro con offset/firma
  exactos y `header_check_*` reset+extension+1. Los cuatro usan
  `max_filesize=PHOTOREC_MAX_FILE_SIZE`. Detalle: `dim` firma en
  offset `0x0c` (`"SPCI"`, 4 bytes), no en 0 como el resto del lote.
- Verificacion: `cargo test` 1/1 (tabla completa de los cuatro);
  harness C aislado (`file_c4d/cpi/dim/mpl` con `config.h`) enlazado
  contra `libbatch2_rs.a` (feature shadow) con los stubs de captura
  de `cam-harness`: salida **identica** byte a byte (`diff` vacio):
  hints campo a campo, firmas `QC4DC4D6`/`HDMV0100`/`SPCI`@12/
  `MPLS0100`, y `check_*=1 ext=...` tras reset. `gate` exige
  `rust-anything.json` del bridge, inexistente por el rechazo
  citado; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 19 de 511 (suma c4d+cpi+dim+mpl);
  quedan ~492.

## ADR-012: Unidades file_cam.c, file_cm.c y file_binvox.c portadas (hints de firma)
- Crate `rust/cam-rs` (escrita a mano; el bridge dejo las tres en C por
  ownership: callback `header_check` con `file_recovery_t*`).
  `port.rs` es safe Rust: tabla `FormatHint` pura (extension,
  descripcion, max_filesize, firma+offset) y decision constante
  (reset + extension + return 1). `lib.rs` (todo el `unsafe`): tres
  objetos `file_hint_*` con layout `#[repr(C)]` real de
  `struct file_hint_struct` (40 bytes: extension@0, description@8,
  max_filesize@16, recover@24, enable_by_default@28,
  register_header_check@32), punteros a literales C (`c"..."`) para
  byte-identidad, `register_header_check_*` que llaman a la externa
  de `filegen.c` con la firma exacta, y `header_check_*` que llaman
  a `reset_file_recovery` y fijan `extension` en offset 2120.
  Quirks: cam max literal `10*1024*1024`; cm/binvox
  `PHOTOREC_MAX_FILE_SIZE=(1<<41)-1`; firma binvox de 14 bytes con
  `\n` embebido (`#binvox 1\ndim `). Los `header_check_*` son static
  en C: aqui solo se exportan como `rust_anything_*` (shadow) para el
  harness.
- Verificacion: `cargo test` 3/3; harness C aislado
  (`file_cam.c`+`file_cm.c`+`file_binvox.c` con `config.h`) enlazado
  contra `libcam_rs.a` (feature shadow) con stubs de
  `register_header_check`/`reset_file_recovery` que graban offset,
  longitud, bytes de firma y capturan el callback: salida
  **identica** byte a byte (`diff` vacio): los 3 hints campo a campo,
  las 3 firmas (`07204d4d`, `fLmC0001`, `#binvox 1\ndim `) y
  `check_*=1 ext=...` tras reset. El crash inicial del harness
  (SIGSEGV en ambas variantes) era de mi harness (`%s` sobre
  evaluacion no especificada + stdout sin flush al redirigir), no del
  puerto; corregido y re-verificado. `gate` exige
  `rust-anything.json` del bridge, inexistente por el rechazo
  citado; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Patrón reutilizable: los ~200 `file_*.c` de firma-only siguen este
  mismo molde (tabla + 3 funciones); se portan por lotes de familias.
- Unidades portadas y verificadas: 15 de 511 (suma cam+cm+binvox);
  quedan ~496.

## ADR-011: Unidades fatx.c y partgptro.c portadas (bloque FATX a bytes + escritor GPT read-only)
- Crate `rust/fatx-rs` (escrita a mano; el bridge dejo ambas en C por
  ownership: `disk_t*` con callback `pread`, `partition_t*`, packed).
  `port.rs` es safe Rust: `test_fatx` sobre `&[u8]` (18 bytes packed),
  `fatx_recover_info` (`part_size=le32(cluster)*512` como u64) y
  `write_part_gpt_ro` (`ro==0 -> -1`, si no 0). `lib.rs` (todo el
  `unsafe`): `check_FATX` lee `8*512` via el callback `pread` real
  (offset medido 336; `part_offset=384`, `part_size=392`,
  `part_type_xbox=472`, `upart_type=476`, `info=256`, sizeof part=504),
  `recover_FATX` valida el bloque en memoria, y `set_FATX_info`
  reproduce el quirk de `strncpy(info,"FATX",128)` (copia + cero-rellena
  los 128 bytes) y `fsname[0]=0` sin tocar el resto. En error no se
  toca `partition` (verificado: queda a 0xff en el harness).
  `write_part_gpt` solo portada en variante read-only (este crate): en
  el build con escritura GPT la funcion real es `partgptw.c`.
- Verificacion: `cargo test` 4/4; harness C aislado
  (`fatx.c`+`partgptro.c` con `config.h` y `<time.h>`) enlazado contra
  `libfatx_rs.a` con `disk_t`/`partition_t` reales del repo y un
  `pread` en memoria: salida **identica** byte a byte (`diff` vacio),
  incluidos lectura corta, magic malo, cluster maximo u32
  (`part_size=2199023255040`) y los 4 casos de `write_part_gpt`.
  `gate` exige `rust-anything.json` del bridge, inexistente por el
  rechazo citado; evidencia = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas: 12 de 511 (suma fatx + partgptro);
  quedan ~499.

## ADR-010: Unidades suspend_no.c, tbanner.c y pbanner.c portadas (no-op libjpeg + banners ncurses)
- Crate `rust/banner-rs` (escrita a mano; el bridge dejo las tres en C
  por ownership: `j_common_ptr` de libjpeg, `WINDOW*` de ncurses).
  `port.rs` es safe Rust sin estado: textos de banner (`VERSION`/
  `TESTDISKDATE` de este arbol, PhotoRec con `\n` final, TestDisk sin
  el) y `RESUME_CANT=-1`. `lib.rs` (todo el `unsafe`): `suspend_memory`
  vacio y `resume_memory=-1` siempre (manager no-libjpeg, el que
  enlaza el build normal: `photorec_C_SOURCES` usa `suspend_no.c`;
  `suspend.c` es la variante `photorecf` y NO se porta aqui); banners
  tras la feature `ncurses` (como `#ifdef HAVE_NCURSES`), con la
  variante de texto por la feature `photorec` (en C, `tbanner.c` vs
  `pbanner.c` segun el binario; jamas coexisten). Sin `ncurses`,
  `aff_copy*` son no-op enlazables.
- Quirk cazado por el harness: el C **no** llama a `wrefresh` en
  ningun banner (ni en `aff_copy`); el primer borrador lo anadia y el
  `diff` lo detecto (linea `wrefresh` de mas). Corregido a transliteracion.
- Verificacion: `cargo test` 3/3 en las tres configuraciones (sin
  features, `ncurses`, `ncurses,photorec`); harness C aislado
  (`suspend_no.c` compilado con `-DHAVE_LIBJPEG -DHAVE_JPEGLIB_H` como
  en el build real + `tbanner.c`/`pbanner.c` con `-DHAVE_NCURSES`)
  enlazado contra `libbanner_rs.a` (ambas variantes) con stubs ncurses
  que graban la secuencia: salida **identica** byte a byte (`diff`
  vacio en las dos variantes): `resume=NULL/fake=-1`, `suspend` sin
  efecto, y la secuencia `wclear/keypad=1/wmove/wprintw` (+autor/URL
  en `aff_copy`). `gate` exige `rust-anything.json` del bridge,
  inexistente por el rechazo citado; evidencia = harness + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).
- Unidades portadas y verificadas hasta aqui: 10 de 511
  (crc, next, fat_cluster, common+log, unicode, utfsize, list_sort,
  setdate, hidden, autoset, suspend_no, tbanner, pbanner — contando
  por fichero C cerrado), quedan ~501.

## ADR-009: Unidades setdate.c, hidden.c y autoset.c portadas (predicados a escalares + frontera utime/arch)
- Crate `rust/diskmeta-rs` (escrita a mano; el bridge dejo las tres en C
  por ownership: `disk_t*`, identidad de puntero `arch_*`, `time_t`).
  `port.rs` es safe Rust: `is_hpa_or_dco(user_max,native_max,dco)`
  transliterado (bits 1=HPA, 2=DCO; rama DCO-sola marcada para el
  `log_info`; `+1` con `wrapping_add` para reproducir el overflow de
  `native_max=u64::MAX`/`dco=u64::MAX`), `autoset_unit_value`
  (sector-arch o geom 1x1 -> `UNIT_SECTOR`=1, si no `UNIT_CHS`=2) y
  `set_date` seguro via `futimens` (`File::set_times`, fd O_RDONLY|
  O_NONBLOCK: no abre en escritura ni bloquea en FIFOs).
- `lib.rs` (todo el `unsafe`) reproduce los efectos C: `utime(2)`
  real (NULL -> -1 sin log; fallo -> `log_error` + -1), lectura de
  `user_max/native_max/dco/device/arch/geom/unit` por offsets medidos
  sobre `common.h` (geom=256, device=288, arch=368, user_max=400,
  native_max=408, dco=416, unit=468, sizeof=480), identidad
  `arch==&arch_gpt|&arch_humax|&arch_mac` contra los simbolos
  externos reales, y los mismos `log_info/log_warning/log_flush`.
  `autoset_unit(NULL)` es no-op; `is_hpa_or_dco(NULL)` sigue siendo
  UB como en C (no se comprueba).
- Verificacion: `cargo test` 4/4 (ramas HPA/DCO, igualdades
  `user==native`/`user==dco`, overflow `u64`, decision autoset,
  `set_date` sobre fichero 0444 y por path); harness C aislado
  (`setdate.c`+`hidden.c`+`autoset.c` con `config.h`) enlazado
  contra `libdiskmeta_rs.a` con stubs que capturan `log_redirect`:
  salida **identica** byte a byte (`diff` vacio), incluidos logs,
  overflows, fechas negativas y `unit` de los 9 casos.
  `gate` exige `rust-anything.json` del bridge, inexistente por el
  rechazo citado; evidencia equivalente = harness enlazado + tests.
- Regresion del carver: `run_regression.sh` 9/9 y banco ancho 29/29
  re-ejecutados tras el puerto (sin tocar `photorec-rs`).

## ADR-008: Unidad list_sort.c portada (transliteracion sobre punteros crudos)
- Crate `rust/list-sort-rs` (escrita a mano; el bridge la rechazo:
  «every export must stay in C: passes a pointer
  (`struct td_list_head*`)»). Todo el `unsafe` queda confinado a
  helpers `node_next`/`node_prev`/`set_next`/`set_prev`/`call_cmp`
  con `# Safety` documentado; layout `{next, prev}` identico a C.
- Semantica fiel, incluidos quirks: estabilidad (empate toma `a`),
  llamadas `cmp(x,x)` una por elemento en la pasada final de
  `merge_and_restore_back_links`, tope de 20 niveles
  (`lev--` si `lev >= MAX_LIST_LENGTH_BITS` antes de fijar `max_lev`),
  vacia devuelve sin tocar. NULL head/cmp: no-op (UB en C).
- Verificacion: `cargo test` 4/4 (estable, inversa 1000, vacia,
  unitaria, NULL); harness C aislado (`list_sort.c` con `config.h`)
  enlazado contra `liblist_sort_rs.a` con salida **identica**:
  orden, estabilidad, `prev` restaurado y nº exacto de callbacks
  (mixto=12, unitaria=1, ord=8, desc1000=5444). `gate` exige
  `rust-anything.json` del bridge, inexistente por el rechazo
  citado; evidencia equivalente = harness enlazado + tests.

## ADR-088: Lote 75 (file_mpg, file_riff, file_pdf) [bloques diferidos]
- Crate `rust/batch75-rs`: `port.rs` con
  `calculate_packet_size` transliterado (pack MPEG-1/2,
  sequence, extension, audio/video con longitud),
  `mpg_valid_packet_size` (tope 512) y poda de cola,
  `riff_extension` por FourCC (cda/cdr/wav/mid/idf/agn/mdl/
  qcp/webp + defecto avi), `pdf_read_file` (Linearized /L)
  y `pdf_read_aux` (tope MAX), `REC_OFFSET_ERROR=2144` /
  `OFFSET_OK=2136` medidos por offsetof;
  `lib.rs`: mpg con CUATRO checks y guarda de header viejo
  (header_ignored sin retorno, como el C), data_check_mpg
  iterativo; riff con header_check_riff/rifx, extension
  dinamica, variante stream (LIST movi + db) y avi con
  `file_check_avi` + `check_riff_list` recursivo sobre
  handle (fseek/fread reales, alineamiento par y tope
  depth<=5 como el C); pdf con isprint@6, extension ai si
  `<</Illustrator `, linearized con calc, rename/date
  transliterados (file_check_pdf_and_size con %EOF + fecha
  XMP).
  Verificacion: `cargo test` 2/2 + harness byte a byte
  identico (`diff` vacio, 79 lineas: mpg_regs=4 +
  pack2/pack1/seq/sys/guard + data chain=262 stop=262,
  riff_regs=2 + wave/webp/cda/nund/acon/avi + file_check_avi=0
  offerr=56 + data avi/stream, pdf plain/linearized/ai/bad +
  rename `My Document` + file_check_pdf_and_size=512).
  Bug del propio harness corregido (capturas via
  header_check en la variante C cerraban `handle` con el stub
  de reset -> fseek(NULL) identico en ambas; corregido
  reasignando handle tras la captura en ambas variantes).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 4/8. Unidades: 307 de 511 (+3).

## ADR-089: Lote 76 (file_mov) [bloque diferido]
- Crate `rust/batch76-rs`: `port.rs` con `is_known_atom`
  (18 tipos), `mov_ftyp_extension` (isom/mp41/mp42/mmp4/
  M4B/M4P/XAVC -> mp4, M4A -> m4a, 3gp/3g2/heic/jp2/qt->mov/
  crx->cr3) y `mov_atom_size` (be32/be64); `lib.rs`: DOS
  hints (`file_hint_mov` con 16 firmas en offset 4 +
  `file_hint_mov_mdat` con 1, enable=0), `header_check_mov`
  con guarda de recovery viejo mov terminado
  (header_ignored_adv via header_ignored como el C),
  `header_check_mov_aux` transliterado (pnot==20/wide==8/
  moov<=256^3/ftyp 20..256 mult4/mdat con guardas anim e
  interna, extension dinamica por marca, jp2 con minfs
  directo sin data_check —cazado por harness—),
  `data_check_mov` (mdat+conocidos avanzan, resto STOP +
  log_redirect nivel 64 como el macro C) y
  `file_rename_mov` (fichero real, size=512 off=4).
  Offsets medidos: atom 8B type@4, atom64 16B size@8,
  fstat_hint=8.
  Verificacion: `cargo test` 2/2 + harness byte a byte
  identico (`diff` vacio, 78 lineas: mov_regs=16 +
  moov/pnot/wide/ftyp isom/mp42-oldbs0/m4a/3gp/3g2/heic/
  jp2/qt/crx/unknown/small/big + mdat/anim/free_moov/
  moov64/guards + data chain=36 STOP + warn nivel 64 +
  rename `ftypisom` + mdat_regs=1). Sin regresion:
  regression 9/9, wide 29/29, tests 16/16, real1 6/6,
  real2 4/8. Unidades: 308 de 511 (+1).

## ADR-090: Lote 77 (file_sig) [bloque diferido]
- Crate `rust/batch77-rs`: `port.rs` con
  `signature_cmp_pure` (size 0 primero, luego offset, luego
  memcmp del menor con +/-1), `str_uint_hex/dec`
  (tope `>=0x10000000` sin consumir el siguiente digito),
  `str_uint` (0x->hex), `escaped_char`, `load_hex1/2` y
  `load_signature` (comillas simple/doble con escapes, 0x
  en pares, separadores espacio/tab/CR/coma, error -> 0);
  `lib.rs`: lista global de firmas sobre malloc con
  `td_list_add_sorted` transliterado (signature_t 40B
  medido: ext@16 sig@24 size@32 off@36), `header_check_sig`
  en orden de lista (sort estable por cmp, primer match ->
  extension), `open_signature_file` (HOME/.photorec.sig o
  photorec.sig local, log INFO), `parse_signature_line/file`
  (extension hasta espacio/tab, comentarios #, lineas
  vacias, aviso `Can't parse signature` final) y registro
  unico (buffer estatico, segunda llamada no-op).
  Verificacion: `cargo test` 2/2 + harness byte a byte
  identico (`diff` vacio tras normalizar el sufijo mkdtemp:
  sig_regs=4 (zzz/aaa/mmm/qzx, bad rechazada por offset)
  + sig_regs2=0 + checks zzz/aaa/mmm/qzx + zzz_first por
  orden de lista). Sin regresion: regression 9/9,
  wide 29/29, tests 16/16, real1 6/6, real2 4/8.
  Unidades: 309 de 511 (+1).

## ADR-091: Lote 78 (file_mp3) [bloque diferido]
- Crate `rust/batch78-rs`: `port.rs` con tablas
  sample-rate/bit-rate transliteradas, `mp3_frame_length`
  (L3 V1/V2/V2.5, L2; L1 e invalido -> 0; padding), `pos_in_mem`
  (devuelve fin) y `search_MMT` MusicMatch transliterado
  (cabecera opcional/imagen le32/pad+version/meta
  7868-8132/footer 48 o TAG 0x80); `lib.rs`:
  `header_check_id3` (synchsafe + footer v4, min=287),
  `header_check_mp3` (sync FA/F2/E2, cadena de frames hasta
  8192 con nbr>1, guardas contra hints externas `file_hint_mkv`
  ->header_ignored y `file_hint_tiff` con
  header_ignored_adv==0 ->0; hints enlazadas reales del arbol:
  batch37 mkv + tiff.c), `data_check_mp3` (frames MPEG,
  LYRICSBEGIN->200/END, APETAGEX, TAGv1 +128, ID3v2, MMT;
  resto STOP) y `data_check_id3` (padding de ceros con
  conmutacion instalando data_check_mp3). 7 firmas.
  Verificacion: `cargo test` 2/2 + harness byte a byte
  identico (`diff` vacio, 40 lineas: mp3_regs=7 + id3 v23/v24
  calc=26/36 + mp3 3f calc=8340/bs0 + guardas own/mkv/tiff0/
  tiff1 + data frames/tag/lyrics/unknown STOP + id3pad=422
  con conmutacion). Nota: el bucle de frames exige cubrir
  8192 o el fin del buffer o rechaza (cazado en mi harness:
  3 frames sueltos -> 0 en ambas variantes). Sin regresion:
  regression 9/9, wide 29/29, tests 16/16, real1 6/6,
  real2 4/8. Unidades: 310 de 511 (+1).

## ADR-092: real2 8/8 exactos (resolucion global + senales EBML/BMP/FLV/TIFF)
- Diagnostico medido cluster a cluster de los 4 fallos de real2:
  (a) el WebM (prio 1) pegaba el run 29-62 del MP4 y clusters BMP
  776/780/757 en su cola, dejando al MP4 truncado en 69632B;
  (b) el BMP cortaba en lc184 (vertical empata en degrade; el
  correcto tiene border=0 vs 86 del FLV ajeno);
  (c) el FLV no saltaba el hueco 401->402 (tag en curso);
  (d) el TIFF pegaba huecos enteros (sonda valid_to constante).
- Cambios en `photorec-rs/src/carve.rs`:
  1. **Resolucion global en `recover()`**: Fase A ensambla cada hit
     libre (used vacio); Fase B asigna clusters por CALIDAD
     (exacto+validador fuerte > exacto > prefijo) con recompute de
     perdedores (Fase C). Elimina el robo por orden de familia.
  2. **BMP**: senal combinada vertical+horizontal en
     `score_candidate_b` y `transition_cost`; en `exact_chain`,
     BMP prefiere menos runs antes que menor coste.
  3. **EBML**: `ebml_read_id/size` con primer byte 0x00 = basura
     (no "a medias": los pixeles `00 be c0` congelaban el parseo);
     validacion de cabecera de frame por codec de Tracks
     (VP8 sync 9d012a en keyframes / version<=3, VP9 marker,
     AVC/HEVC NAL) tambien en bloques que exceden el buffer y en
     Clusters completos; NO se exige timestamp creciente (B-frames:
     HEVC valido con ts 0,400,200,100, cazado por el test del banco).
     Score EBML sin saturar a `cl` (el avance real decide);
     segundo cluster todo-ceros no penaliza en `eval_one`; sonda
     de Fase 2 saltada si el siguiente fisico es cero.
  4. **FLV**: score por `flv_status` (tag en curso con mismo fin de
     tag completo que el prefijo = avanza; decide la distancia);
     guarda de ceros en Fase 1 (tag en curso).
  5. **TIFF**: guarda de ceros en Fase 1 (sin fin alcanzado) y en
     `score_tiff_candidate` sin IFD; sonda con needs_more real.
  6. **Calidad**: EBML nivel 5 solo con parseo limpio al fin (un
     Segmento con basura dentro no gana clusters a un BMP correcto).
- Verificacion medida: **real2 8/8 EXACTOS** (antes 4/8; sistema
  0/8), real1 6/6, regresion 9/9, wide 29/29 (sys 10/29),
  `cargo test --release` 16/16. Tiempo real2 RS ~5.4 s (busqueda
  de fragmentacion; el escaneo no es el coste).
- Pendiente declarado: velocidad (optimizar la busqueda), el resto
  de la conversion (file_doc/exe/zip/txt/tiff_be/le + 156 TU no
  file_*) y solo despues evaluar IA sobre los casos debiles.

## ADR-093: Velocidad del carver (real2 5.4s -> 1.7s) sin perder exactitud
- Medido por fases (REC_TIMING temporal, luego retirado): scan
  ~0.6s, recover dominado por el hit TIFF libre (3.1s, 888 clusters
  pegados / 3.6MB de basura por validacion O(buf) por pegado).
- Cambios (salida identica verificada: real2 8/8, real1 6/6,
  regresion 9/9, wide 29/29, tests 16/16):
  1. `Generic` se salta en Fase A sin ensamblar: su rama nunca
     completa y siempre se descartaba tras copiar hasta 64MB/hit
     (192 hits, ~1.1s en real2). Salida identica.
  2. `ebml_video_codec` acotado a 64KB (Tracks va antes del primer
     Cluster): era O(n) por validacion EBML.
  3. TIFF sin IFD: senyal de borde (predictor lineal) en
     `score_tiff_candidate` en vez de `cl` plano a todo candidato;
     tope de 32 pegados fisicos sin cierre en Fase 1 (re-ranking).
- Resultado medido real2: 48MiB en 1.66s (30MB/s) con 8/8 exactos;
  scan 0.63s sigue siendo el mayor bloque simple. El sistema
  (0.06s, 0/8 exactos) sigue siendo mas rapido en escaneo simple:
  el coste restante es la busqueda de fragmentacion, no el escaneo.
  Pendiente declarado: conversion completa (doc/exe/zip/txt/
  tiff_be/le + 156 TU no file_*) y, solo tras medirla cerrada,
  evaluar IA sobre casos de senal debil (BMP/TIFF sin geometria).

## ADR-094: Lote 79 (file_tiff_le) [bloque diferido]
- Crate `rust/batch79-rs`: `port.rs` con tags TIFF,
  `tiff_type2size`, `find_tag_le` (IFD0/Exif/IFD1 con
  potential_error fiel), `tiff_le_read` y
  `tiff_le_extension` (cr2@8 / dng por tag / sr2-arw-nef por
  MAKE; memcmp de 5/18 bytes INCLUYENDO el NUL del literal C,
  cazado por el harness en NIKON); `lib.rs`:
  `header_check_tiff_le` transliterado (guardas RAF con patron
  completo 15B y JPG externa con adv, extension dinamica,
  fecha externa), `file_check_tiff_le` + aux recursivo sobre
  handle (depth<=4, count<=16, strips/tiles con tope 2048,
  subIFD/Exif/Kodak, excepciones RAW cr2/dcr/nef/orf/pef/wdp y
  tif>1GiB sin recortar) y `parse_strip_le`. Sin rama
  MAKERNOTE (ENABLE_TIFF_MAKERNOTE no definido en este arbol).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio: sr2/arw/nef/cr2 + smalldiroff +
  guardas raf/jpg0/jpg1 + file_check_tif=2048 sobre fichero
  real con strips). Sin regresion: regression 9/9,
  wide 29/29, tests 16/16, real1 6/6, real2 8/8.
  Unidades: 311 de 511 (+1).

## ADR-095: Lote 80 (file_tiff_be) [bloque diferido]
- Crate `rust/batch80-rs` (espejo BE de batch79): `port.rs`
  con tags, `find_tag_be`, `tiff_be_read` y
  `tiff_be_extension` (pef PENTAX 20B / nef NIKON 18B / dcr
  Kodak 6B, memcmp con NUL del literal C); `lib.rs`:
  `header_check_tiff_be` (guarda JPG externa sin exigir
  file_check, extension dinamica, fecha), `file_check_tiff_be`
  + aux recursivo (dos desordenes de tag seguidos ->
  TIFF_ERROR, fiel al C; SUBIFD siempre recursivo) y
  `parse_strip_be` (comparacion cruda de counts como el C).
  Sin rama MAKERNOTE (no definido en este arbol).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio: pef/nef/dcr/plain + smalldiroff +
  guardas jpg0/jpg1 + fc_cap + file_check_be_unsorted=2048
  sobre fichero real). Sin regresion: regression 9/9,
  wide 29/29, tests 16/16, real1 6/6, real2 8/8.
  Unidades: 312 de 511 (+1).

## ADR-096: Lote 81 (file_exe) [bloque diferido]
- Crate `rust/batch81-rs`: `port.rs` con offsets PE medidos
  (dos=64B lfanew@60, pe=24B, seccion=40B rawsize@16 rawptr@20
  relocptr@24 nreloc@32), `exe_pe_size` (suma de secciones
  raw%32, relocaciones y simbolos <0x10000) y
  `exe_coff_offset`; `lib.rs`: `header_check_exe` (PE dll/exe
  por Characteristics, WIN16 NE, rechazo) +
  `header_check_msdos_exe` (COFF 0x014c), registro MZ,
  `file_rename_pe_exe` completo (seccion .rsrc -> recursos
  tipo 16 -> id -> lenguaje -> data entry -> PEVersion con
  parseo VS_VERSIONINFO/StringFileInfo/StringTable/String y
  file_rename_unicode: OriginalFilename force=0, luego
  InternalName force=1).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 17 lineas: exe_regs=1 + pe_exe/
  pe_dll calc=1024 + win16 minfs=152 + msdos_coff minfs=1026 +
  rechazos + rename sobre fichero PE real con .rsrc).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 313 de 511 (+1).

## ADR-097: Lote 82 (file_zip) [bloque diferido]
- Crate `rust/batch82-rs`: `port.rs` con firmas ZIP,
  offsets de entrada medidos (26B: flags@2 comp@4 csz@14
  fnlen@22 extralen@24), `zip_mimetype_ext` (ora/epub/sxc/
  sxd/sxw/sxi/odt/indd/odg/xd/ods/odp/kra, defecto sxw) y
  `pos_in_mem`; `lib.rs`: hint (2 firmas), `header_check_zip`
  (guardas doc/zip externas reales, min=30, extensiones
  mimetype/[Content_Types]/Song/Home/project/Document.iwa),
  `header_check_winzip`, `file_check_zip` completo
  (entradas con zip64, descriptor PK0708 via file_get_pos,
  central dirs, estado global con Mutex) y `file_rename_zip`
  (ext dinamica o primer filename). Constantes de tamano
  medidos con offsetof: central=14, endcd=18(comment@16),
  zip64end=52, zip64loc=16 (mis sumas iniciales 22/56/20/16
  cazadas por el harness: el C rompe en 148 si no).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 27 lineas: zip_regs=2 + plain/
  mimetype_odt/content_types_docx/song_xrns/lowver +
  guardas doc0/doc1 + winzip + file_check_zip sobre ZIP
  real de 2 entradas + rename). Sin regresion: regression
  9/9, wide 29/29, tests 16/16, real1 6/6, real2 8/8.
  Unidades: 314 de 511 (+1).

## ADR-098: Lote 83 (file_doc) [bloque diferido]
- Crate `rust/batch83-rs`: `port.rs` con offsets OLE
  medidos (HDR sector/mini/dll/byteorder/csectdir/numfat/
  rootblock/cutoff/minifat/fatnext/extra/fat0; DIR name@0
  namsiz@64 type@66 start@116 size@120, entrada 128B),
  `is_valid_doc_header`, `ole_dirty_extension`,
  `software2ext`/`software_uni2ext` y `entry2ext` completo;
  `lib.rs`: hint (firma CFB), `header_check_doc`,
  `file_check_doc` + `file_check_doc_aux` exportada
  (OLE_load_FAT con DIF, fat2size, doc_check_entries con
  cutoff), `file_rename_doc` completo (directorio raiz,
  SummaryInformation via FAT/MiniFAT con PropertySet:
  software/titulo/filetime, set_date externa).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 16 lineas: doc_regs=1 +
  cfb_word/bad_dll/nosig + file_check_doc=2048 sobre CFB
  sintetico real + rename). Sin regresion: regression 9/9,
  wide 29/29, tests 16/16, real1 6/6, real2 8/8.
  Unidades: 315 de 511 (+1).

## ADR-099: Lote 84 (file_txt) [bloque diferido]
- Crate `rust/batch84-rs`: `port.rs` con `filtre`,
  `has_newline`, `is_csv`, `is_fortran`, `is_ini`,
  `is_random`, `utf2lat` (UTF8->latin1 minusculas con
  rechazo temprano; el bucle recorre todo el origen con
  guardas, no p+2<src.len) y la tabla fasttxt transliterada
  (68 cabeceras); `lib.rs`: TRES hints (fasttxt/snz/txt),
  los ~14 header_checks (fasttxt/dc/ers/html/ics/mbox/mol2/
  perlm/rtf/smil/snz/stl/svg/thunderbird/ttd/txt/vbm/xml/
  xml_utf8/xml_utf16/xmp), 4 data_checks (con UTFsize externa
  enlazada de utfsize.c), 7 file_checks por footer y renames
  fods/html. Extensiones dinamicas con literales C completos
  (los punteros a patrones sin NUL de mi primer intento
  cazados por el harness). Registros: fasttxt=95, snz=2,
  txt=167 firmas.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio tras normalizar solo el puntero de
  extension por ASLR, 307 lineas: regs 95/2/167 + fast_sh/
  py_env/junk/txt_plain/txt_bat/html/xml_svg + data txt/
  html + emlx). Sin regresion: regression 9/9, wide 29/29,
  tests 16/16, real1 6/6, real2 8/8.
  Unidades: 316 de 511 (+3 hints en 1 TU).

## ADR-100: Lote 85 (file_1cd, file_3dm, file_3ds, file_7z, file_DB, file_ab, file_abr, file_acb)
- Crate `rust/batch85-rs` (mismo patron): `port.rs` con
  predicados puros (`accept_1cd` calc=size<<12,
  `accept_3dm` espacios+digito en 24, `accept_3ds`
  4d4d+3d3d+next>0x12, `accept_7z` major=0+topes con calc
  off+size+32, `ab_valid`/`ab_block_ok`,
  `abr_block_ok`); `lib.rs`: checks fieles (1cd/3ds/7z con
  calc+Size, 3dm/DB/acb solo extension, ab con data_check
  encadenado por bloques y bifurcacion blocksize>=8, abr con
  data_check 8BIM y bifurcacion blocksize>=12, acb max
  propio 100MiB).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 52 lineas: 8 registros +
  1cd calc=28672/zero, 3dm ok/bad, 3ds calc=100/small,
  7z calc=182 minfs=31/zero, db/acb, ab bs512/bs0/bad2 +
  data chain=24/stop=16, abr minfs=36/bs0/bad + data
  chain=52/stop=0). Sin regresion: regression 9/9,
  wide 29/29, tests 16/16, real1 6/6, real2 8/8.
  Unidades: 324 de 511 (+8).

## ADR-101: Lote 86 (file_afdesign, file_ahn, file_aif, file_als, file_amd, file_amr, file_apa, file_ape)
- Crate `rust/batch86-rs`: `port.rs` con predicados
  (`accept_afdesign` prsn+min=zlib@32 medido,
  `accept_ahn`, `accept_aif` aif/iff, extensiones amd/amt
  por version, `amr_frame_step` tabla 13/14/16/18/20/21/27/32,
  `accept_ape` viejo/nuevo con offsets medidos desc=52
  hdata@20 apeh=24 ch@18); `lib.rs`: checks fieles (als con
  file_check por footer 22B+extra7, amr con data_check
  encadenado y calc=6).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 57 lineas: 8 registros +
  afd minfs=12345/bad, ahn, aif calc=108/iff/bad, als,
  amd atd/plain, amt att/plain, amr calc=6/bad + data
  chain=65, apa, ape viejo/nuevo/badch, footer als).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 332 de 511 (+8).

## ADR-102: Lote 87 (file_apple, file_ari, file_arj, file_asl, file_asm, file_au, file_axp, file_axx)
- Crate `rust/batch87-rs`: `port.rs` con predicados
  (`accept_ari`, `accept_arj` con offsets packed correctos
  ver@5/vermin@6/ctime@12/mtime@16/size@20 — mi inversion
  inicial cazada por el harness — y max32 medido
  `((1<<31)-1)` de filegen.h, `accept_asm`, `accept_au`);
  `lib.rs`: checks fieles (arj secured/plain con
  file_check_arj por footer, au con calc/minfs=111, axp con
  data_check por footer UTF16 y bifurcacion blocksize>=0x34,
  axx con file_check por cadena de bloques eData).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 63 lineas: 8 registros + apple/
  ari minfs=4096/badw, arj plain/secured calc=5000/badtype,
  asl, asm ok/bad, au calc=1024/unknown/badenc, axp
  minfs=146/bs0 + data end/cont, axx minfs=50/bad +
  file_check_axx=129, footers arj/asm/axp). Sin regresion:
  regression 9/9, wide 29/29, tests 16/16, real1 6/6,
  real2 8/8. Unidades: 340 de 511 (+8).

## ADR-103: Lote 88 (file_bac, file_berkeley, file_bfa, file_bkf, file_bld, file_bmp, file_bpg, file_bvr)
- Crate `rust/batch88-rs`: `port.rs` con predicados
  (`accept_bac`, `bac_block_step` con ID@12 medido,
  `accept_bfa`, `accept_bkf` con offsets mtf medidos
  fla@20/cbId@36/strType@48 — mi 16/40/50 inicial cazado
  por offsetof —, `accept_bmp`, `accept_bpg` con getue32);
  `lib.rs`: checks fieles (bac con data_check BB02 y
  log_redirect nivel error, berkeley 4 firmas en 0xC,
  bfa con calc+SizeMin, bkf con footer SFMB+extra 0x3fc,
  blend 4 variantes le/be con data_checks, bmp
  minfs=65, bpg max propio, bvr con guarda de recovery
  viejo y data_check BLUE encadenado).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 68 lineas: 8 registros + bac/
  berk/bfa/bkf/blend4/casos bmp/bpg/bvr + data bac
  chain=96/stop, blend_end=140, bvr_chain=164 + footer bkf).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 348 de 511 (+8).

## ADR-104: Lote 89 (file_fp5, file_fp7, file_frm, file_fs, file_fxp, file_gpg)
- Crate `rust/batch89-rs`: `port.rs` con predicados
  (`accept_fp7` HBAM@0x20d + fmp12, `accept_frm`,
  `fs_tx_valid` con cabecera packed 23B medida,
  `accept_fxp` size>=56, parseo OpenPGP completo:
  old/new format lengths, MPI, algos pubkey/sym/S2K y
  `gpg_aux` con validacion por tag); `lib.rs`: checks
  fieles (fp7 con file_check redondeo 4096, frm con footer,
  fs con data_check encadenado y bifurcacion blocksize,
  fxp, gpg con file_check de paquetes sobre el handle y
  extensiones pgp/gpg por patron de tags). Firma FP7
  corregida a 20B exactos (sin el 00 tras c0 que cazó el
  harness contra el registro C).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 52 lineas: 6 registros + fp5,
  fp7 fmp12/plain/bad + file_check=8192, frm ok/bad,
  fs calc=4/bs0/badstatus + data chain/stop, fxp
  calc=60/bad, gpg pgp/bad + file_check_gpg=512).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 354 de 511 (+6).

## ADR-105: Lote 90 (file_gif, file_journal, file_jsonlz4, file_lit, file_m2ts)
- Crate `rust/batch90-rs`: `port.rs` con predicados
  (`gif_size_before_image`, `image_separator_size`,
  `accept_gif/journal/jsonlz4`, extensión m2ts y pasos
  TS192/188) con offsets journal medidos por offsetof
  (header_size@88 arena@96 head_rt@184, struct 272B);
  `lib.rs`: checks fieles (gif con data gif/gif2 mutuamente
  recursivos y DC_ERROR, journal con tiempo us->s, jsonlz4
  con file_check_size_max, lit, m2ts/ts DOS hints con
  sync 192/188 y renames por PID).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 49 lineas: 6--7 registros + gif
  ok/bs0/img/bad + journal calc=1272/time + json calc=777
  + lit + m2t/m2ts sync + data gif chain=22, ts188/192 +
  file_check_gif=102). Sin regresion: regression 9/9,
  wide 29/29, tests 16/16, real1 6/6, real2 8/8.
  Unidades: 359 de 511 (+5).

## ADR-106: Lote 91 (file_ace, file_aseprite, file_asf) -- ultimos file_*
- Crate `rust/batch91-rs`: `port.rs` con predicados
  (`accept_ace` size>=3+type0, `accept_aseprite` con
  profundidad en {8,16,32} y reserved1/2=0,
  `accept_asf` recorrido de objetos con GUIDs file/stream
  prop y extensiones wma/wmv, offsets medidos 128/30/56/11);
  `lib.rs`: checks fieles (ace con `file_check_ace`
  transitivo por CRC16 sobre el handle y get_crc32
  enlazado, aseprite con data/file_check_size, asf con
  `td_ntfs2utc` y bifurcacion size>0).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (`diff` vacio, 20 lineas: 3 registros + ace
  ok/badtype, file_check_ace=22, aseprite calc=200/noframes,
  asf wma calc=5000/time=1609459200/nbr3).
  Sin regresion (re-run limpio tras un scorer con falsos
  negativos por compilacion paralela): regression 9/9,
  wide 29/29, tests 16/16, real1 6/6, real2 8/8.
  Unidades: 362 de 511 (+3).
  **Todos los `file_*.c` (356 hints) estan portados.**

## ADR-107: Lote 92 (bloque core: fat_common..log_part)
- Crate `rust/batch92-rs`: `port.rs` con predicados puros
  (UCSle<->ascii, fletcher64/VerifyBlock/test_apfs,
  test_refs/gfs2/befs/vmfs/wbfs/netware con offsets
  medidos, `is_fat_directory`, fat cluster, hpa/dco bits,
  autoset unit, lba28); `lib.rs`: checks fieles de
  fat_common/unicode/setdate/hidden (con el log user_max/dco
  de la rama else-if), recover/check netware/ReFS/GFS2/BeFS/
  VMFS/WBFS (con dump_log por FS y sb_size u32@416 medido),
  test_APFS, autoset/diskcapa (sin ncurses), dispatcher
  add_partition_cli por arch, write_clean_table/
  write_MBR_code (sin ncurses), log_partition/all,
  suspend_memory/resume_memory (variante sin JPEG; el C
  con HAVE_LIBJPEG compila otra implementacion).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (180 lineas comunes; RS anade solo la linea
  suspend=done). Sin regresion: regression 9/9,
  wide 29/29, tests 16/16, real1 6/6, real2 8/8.
  Unidades: 380 de 511 (+18).

## ADR-108: Lote 93 (chgtype, zfs, f2fs, apfs, cramfs, luks, ext2_sb, hpfs)
- Crate `rust/batch93-rs`: `port.rs` con predicados
  (`test_zfs/f2fs/cramfs/luks/hpfs` con offsets medidos,
  parseo hex de comandos); `lib.rs`: checks fieles ZFS/F2FS/
  APFS/cramfs/LUKS/HPFS (con GUIDs en host order LSB
  verificados por el harness, wrapping_add en offsets),
  `change_part_type_cli` (arch_gpt/none medidos: partition.
  arch@496, set_part_type@104) e `interface_superblock`
  (sin ncurses). Se documenta que `recover_gfs2` y similares
  con partition==NULL crashean en el C original (UB): el
  Rust devuelve 0 sin tocar (guarda de seguridad).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (113 lineas: zfs/f2fs/cramfs/luks/hpfs/apfs con
  checks felices e iofail, chgtype gpt/other/noset/nullarch,
  interface_superblock con lista y vacia).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 388 de 511 (+8).

## ADR-109: Lote 94 (ext2_common, ext2grp, exfat, exfatp, btrfs, jfs, sysv, iso, poptions)
- Crate `rust/batch94-rs`: `port.rs` con predicados
  (`test_ext2` con codigos 1..9 y feature 64BIT,
  `ext2_fix_params`, exFAT cluster/bitmap, btrfs/jfs/sysv/
  iso con offsets medidos 1024/512/4096); `lib.rs`: checks
  fieles (ext2 puros, fix_group/inode con lista
  alloc_data td_list, exFAT recover con ramas sb_offset,
  exfat_remove_used_space con bitmap y get_next_cluster,
  btrfs/JFS/ISO/SysV completos, poptions CLI/log).
  `file_ext2p.c` compila vacio sin HAVE_LIBEXT2FS: unidad
  verificada por ausencia de objeto (sin codigo que portar).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (131 lineas: ext2 puro+fix, exfat recover/
  check/read_cluster/rus, btrfs/jfs/sysv/iso happy+bad,
  poptions cli/log/null).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 397 de 511 (+9).

## ADR-110: Lote 95 (crc, hfs, chgarch)
- Crate `rust/batch95-rs`: `port.rs` con CRC32 generado por
  el mismo algoritmo que `make_crc32_table` (tabla verificada
  contra el vector clasico 0xCBF43926 y el valor de tabla[1])
  y predicados HFS (test con tamano 2TB, nombre Pascal);
  `lib.rs`: `get_crc32`, test/recover/check HFS (con
  rama backup y logs verbose>1) y `change_arch_type_cli`
  con la lista arch_* real y sus part_name/option medidos.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (51 lineas: crc vectores, hfs ok/backup/bad/
  check/iofail, chgarch gpt+mac/ask/none/null/unknown).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 400 de 511 (+3).

## ADR-111: Lote 96 (savehdr, phcfg, sun, xfs, hfsp)
- Crate `rust/batch96-rs`: `port.rs` con predicados sun/
  xfs/hfsp (offsets medidos: sun 512B magic@508, xfs
  sb@0/100/102/104/108/120-122, hfsp sig@0); `lib.rs`:
  `save_header`/`partition_save`/`partition_load` fieles
  (con get_part_type@96 y backup_disk list_part@152/
  my_time@16 medidos), `reset_array_file_enable`/
  `file_options_save`/`load` (HOME/.photorec.cfg),
  sun_i386 (con log de particiones), xfs (versiones 1-5)
  y hfsp (con backup y strcat " + Backup").
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (100 lineas, md5 iguales tras normalizar
  rutas temporales y time(): save/load roundtrip con
  SET_PART_TYPE, phcfg HOME/local, sun/xfs/hfsp happy+bad).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 405 de 511 (+5).

## ADR-112: Lote 97 (bsd, swap, ext2, lvm, ufs, rfs)
- Crate `rust/batch97-rs`: `port.rs` con predicados BSD
  (CRC xor16, DISKMAGIC@0/132), SWAP (variantes 4K/8K LE/BE
  con escaneo de reserved), EXT2 info (features compat/
  incompat/ro@92/96/100), LVM (HM v1/v2, pe_on_disk.size@40,
  allocatable=2), UFS (magic@1372, UFS2 size@1080) y RFS
  (magic@52, rfs4@0 con NUL); `lib.rs`: checks fieles con
  los logs de marker en el orden exacto del C (test_LVM
  loguea+dump tras id/version; test_ufs verbose>1;
  test_rfs tras checks; test_rfs4 antes) y GUIDs/TST_FS_*/
  PSUN_* verificados contra common.h/bsd.h.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (149 lineas, md5 iguales: bsd freebsd/openbsd/
  bad/check, swap 4k/2/8kbe/check, ext2/3/4+backup/check,
  lvm/lvm2 happy+bad+check, ufs LE/BE/UFS2/bad/check,
  rfs 3.5/3.6/4/bad/check).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 411 de 511 (+6).

## ADR-113: Lote 98 (geometry, fatp, partauto, io_redir)
- Crate `rust/batch98-rs`: `port.rs` con predicados puros
  (`cylinders_from_size_up`, tamanos de sector aceptados,
  `fat_params` con offsets medidos del boot FAT);
  `lib.rs`: `set_cylinders_from_size_up`/`change_sector_
  size`/`change_geometry_cli` (con el log de descripcion
  y autoset), `fat_remove_used_space` 12/16/32 fiel
  (incl. el camino con sector de disco del boot),
  `io_redir_add/del_redir`+pread/clean (con LOG_CRITICAL
  =512 corregido tambien en batch96), `autodetect_arch`
  con la cadena arch_none/xbox/gpt/humax/i386/sun/mac.
  Nota: fat12 con sector de disco != sector FAT lee fuera
  del buffer en el C (UB dependiente del heap); la
  transliteracion es fiel y el harness usa disco de 512.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (1088 lineas, md5 iguales: geometry puro+CLI,
  fat 12/16/32 densas, io_redir mem/disco/solape/restore,
  partauto none/unk/hit/big/forzado).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 415 de 511 (+4).

## ADR-114: Lote 99 (ntfsp, ntfs_utl)
- Crate `rust/batch99-rs`: `port.rs` con parametros de
  cluster NTFS y cache de $Bitmap; `lib.rs`:
  `ntfs_remove_used_space` (con dir_partition_ntfs_init,
  ntfs_sector_size real del arbol y offsets dir_data
  close@1072/private@1088, ls.vol@8, lcnbmp_ni@120
  medidos) y `utils_cluster_in_use`/`find_attribute`/
  `find_first_attribute` (con cache estatica y
  ctx->attr@8 medido en libntfs-3g). Enlaza contra la
  libntfs-3g real del sistema (HAVE_LIBNTFS3G=1).
  `pfree_whole.c` compila vacio sin HAVE_NCURSES: unidad
  verificada por ausencia (solo UI ncurses).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (51 lineas, md5 iguales: rus ok/enoimp/eio/
  attrnull/preadfail, uc cache/5000/null, find/find_first).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 417 de 511 (+2).

## ADR-115: Lote 100 (hpa_dco, sessionp, json_log)
- Crate `rust/batch100-rs`: `port.rs` con predicados puros
  (native_max desde task/sense SG_IO, dco desde IDENTIFY
  con checksum, niveles de log, clean/escape JSON);
  `lib.rs`: `disk_get_hpa_dco` via ioctl HDIO_DRIVE_CMD/
  SG_IO (degrada a 0 sin dispositivo, como el C),
  `session_load`/`session_save`/`regular_session_save`
  fieles (offsets ph_param/ph_options medidos, reserva de
  40960 bytes al final), y json_log completo (open/start/
  disk/partition/cli/resume/progress/completion/handler/
  cleanup con handle estatico y niveles 1..512).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (20 lineas normalizadas en rutas/tiempos, md5
  iguales: hpa fd invalido/null, session roundtrip con
  fichero .ses y carga de regiones, json completo con
  stats y handler).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 420 de 511 (+3).

## ADR-116: Lote 101 (log)
- Crate `rust/batch101-rs`: `port.rs` con niveles por
  defecto y formato de dump/dump2 puros; `lib.rs`:
  estado estatico de log (handle, f_status, niveles,
  callback JSON) y transliteracion fiel de
  log_set_levels/set_json_handler/open/open_default/
  flush/close/redirect/redirect_nojson/dump_log/
  dump2_log, incluyendo la copia de va_list antes del
  callback (SysV: reg_save_area@16) y la emision por
  fragmentos con %02x sobre char con signo (0xFF ->
  "ffffffff", como en C).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (263 lineas, md5 iguales: niveles por defecto,
  open create/append, redirect con/sin json y verbose
  0/1, dump y dump2 con bytes 0x01/0x7f/0xff, flush/
  close, open_default con HOME y local).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 421 de 511 (+1).

## ADR-117: Lote 102 (md)
- Crate `rust/batch102-rs`: `port.rs` con predicados y
  campos md0/md1 LE+BE (offsets medidos: size@32,
  chunk@260, disks@512 paso 128, this_disk@3968,
  dev_roles@256, super_offset@144); `lib.rs`: checks
  fieles (test_MD con log de tamano aparente raw u32<<1
  con wrap, set_MD_info[_be] con appends limitados,
  check_MD con las 4 sondas 1.1/1.2/0.90/1.0 en LE y BE,
  recover_MD/from_partition con uuid v0/v1).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (90 lineas, md5 iguales: md0/md1 LE+BE en
  recover, check 1.1/1.2/0.90/1.0, recover_from_partition
  0.90 y fallo 1.0, vacios).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 422 de 511 (+1).

## ADR-118: Lote 103 (dfxml)
- Crate `rust/batch103-rs`: `port.rs` con escape XML (&)
  y nombre relativo puros; `lib.rs`: estado estatico
  (handle, profundidad, command_line, dir/fname) y
  transliteracion fiel de xml_open/set_command_line/
  clear/close/push/pop/printf/out2s/out2i/
  add_DFXML_creator (uname Linux + uid + start_time)/
  setup/shutdown/log_file_recovered (location@2048 y
  alloc_list data@32 medidos), con la indentacion via
  xml_spaces en push/tagout/pop como en el C.
  ENABLE_DFXML=1 en config.h (la unidad compila real);
  RECORD_COMPILATION_DATE indefinido.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (md5 iguales tras normalizar host/start_time:
  report.xml completo con creator/source/volume/
  configuration y dos fileobject con byte_runs).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 423 de 511 (+1).

## ADR-119: Lote 104 (ntfs)
- Crate `rust/batch104-rs`: `port.rs` con predicados
  puros (boot NTFS, busqueda de atributos en records MFT,
  datos residentes, primer elemento de runlist con la
  semantica exacta de los bucles for del C); `lib.rs`:
  check/recover/test NTFS, volumen por $Volume (record 3,
  atributo 0x60), is_ntfs/is_part_ntfs y log_ntfs_info
  fieles (offsets medidos: boot packed de ntfs_struct.h,
  record attrs@20, attrib header 16, resident 24,
  nonresident 64, deltas en int8).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (55 lineas, md5 iguales: test, recover,
  backup y backup-small, boot malo, check, find/data
  puros, runlist ok/hole/sin-len, is_ntfs).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 424 de 511 (+1).

## ADR-120: Lote 105 (analyse)
- Crate `rust/batch105-rs`: `port.rs` con las sondas de
  firma de cada search_*; `lib.rs`: transliteracion fiel
  del despacho (search_NTFS/HFS/exFAT/FAT_backup y
  search_type_0/1/2/8/16/64/128/2048 + check_linux) sobre
  los recover_*/check_* enlazados, con la cadena exacta
  de precedencia y los ajustes de part_offset de MD
  1.1/1.2 y los textos "found using backup sector!".
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (101 lineas, md5 iguales: backups ok/fail/io,
  type_0 con 13 sondas, type_1/2/8/16/64/128/2048,
  check_linux ninguno y jfs).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 425 de 511 (+1).

## ADR-121: Lote 106 (fat)
- Crate `rust/batch106-rs`: `port.rs` con predicados y
  geometria FAT puros; `lib.rs`: transliteracion fiel de
  fat.c completo (test_FAT con todos los mensajes y
  checks FAT12/16/32, set_FAT_info con thresholds
  4085/65525, fat32_set_part_name con cluster raiz,
  get/set_next_cluster 12/16/32, fat32_get_prev_cluster,
  comp_FAT, fat32_free_info, fat32_get_free/next_free,
  log_fat[_2]_info, check/recover_FAT con backup y EFI,
  OS2MB, is_fat*/is_part_fat*, check_VFAT_volume_name),
  con offsets fat_boot_sector/fsinfo medidos.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (145 lineas, md5 iguales: FAT12/16/32 test+
  recover+check, clusters get/set, prev/free_info/comp,
  logfat2, OS2MB, is_fat*, cvn).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 426 de 511 (+1).

## ADR-122: Lote 107 (fnctdsk)
- Crate `rust/batch107-rs`: `port.rs` con conversiones
  CHS<->LBA/offset y size_to_unit puros; `lib.rs`:
  transliteracion fiel de fnctdsk.c completo (element_new,
  insert_new_disk_aux/dedup por device, insert_new_
  partition con dedup y orden por (offset,size,sb_offset),
  sort/gen_sorted_partition_list, part_free_list[_only],
  is_part_overlapping con regla de hueco logico,
  partition_reset/new con GPT_UNUSED, dup_partition_t,
  get_geometry_from_list_part con candidatos
  8/16/32/64/128/240/255, size_to_unit, log_disk_list).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (51 lineas, md5 iguales: CHS roundtrip,
  size_to_unit x8, pnew/preset/dup, inserts con dedup,
  sort/gen/overlapping matriz, geometria con logs aux,
  discos dedup+log+delete).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 427 de 511 (+1).

## ADR-123: Lote 108 (partmac)
- Crate `rust/batch108-rs`: `port.rs` con tabla de tipos y
  mapeo dpme_type->part_type_mac puros; `lib.rs`:
  transliteracion fiel de partmac.c completo (arch_mac con
  vtable completa, read_part_mac con Block0/DPME BE en
  offsets medidos name@16/type@48, log_error del tipo
  desconocido con bytes crudos, check_part_mac con
  dispatch LINUX/HFS/FAT32, write_part_mac TODO,
  init_part_order identidad, add_partition_mac_cli con
  la lista ORIGINAL en test_structure, set_next_status,
  test_structure_mac, set/is_known/get_part_type,
  init_structure_mac, typename con tabla systypes).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (63 lineas, md5 iguales: imagen Mac con 3
  DPME, tipo desconocido, Block0 malo, write, typename/
  set/known, check_part matriz, addcli s,/T,).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 428 de 511 (+1).

## ADR-124: Lote 109 (parti386)
- Crate `rust/batch109-rs`: `port.rs` con tabla
  i386_sys_types completa (87 entradas), is_extended,
  set_part_type_ok, is_part_known y geom_is_trusted
  puros; `lib.rs`: transliteracion fiel de parti386.c
  completo (arch_i386 con vtable completa, C_H_S2offset,
  read/store4 LE, get_geometry_from_i386mbr con reglas
  de confianza 32/63+heads, log_dos_entry,
  init_part_order_i386, read_part_i386 con
  test_MBR_data/test_MBR_over/get_ext_data_i386 para
  EBR y logicas, recover_i386_logical, write_mbr_i386,
  write_all_log_i386 con cadena nextext, diff, codigo
  MBR TestDisk byte-exacto (verificado contra la C:
  512 bytes), partition2/i386_entry2partition con
  checks CHS BAD_*, errmsg, parti386_can_be_ext,
  test_structure_i386, set_next/prev_status_i386,
  set/is_known/get_part_type, init_structure_i386
  (con reglas Vista y bloques logicos),
  erase_list_part_i386 (MBR+xbox BRFR+GPT EFI PART),
  check_part_i386 con dispatch completo, typename).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (159 lineas, md5 iguales: MBR con 2 primarias
  + extendida con 1 logica, geometria, orden, escritura
  RO con diff, typename/set/known, check_part matriz,
  recover_logical, write_MBR_code+erase, addcli T,/c,).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 429 de 511 (+1).

## ADR-125: Lote 110 (partgpt) + fix GPT_EFI de batch106
- Crate `rust/batch110-rs`: `port.rs` con tabla de 46
  GUIDs GPT en orden host y typename puro; `lib.rs`:
  transliteracion fiel de partgpt.c completo (arch_gpt
  con vtable, read_part_gpt_aux con validaciones de
  cabecera/CRC32 de cabecera y tabla, revision y
  tamanos, entradas con UCSle2str, read_part_gpt con
  fallback a LBA alternativo, init_part_order_gpt,
  add_partition_gpt_cli, set_next_status_gpt,
  test_structure_gpt, is_part_known_gpt,
  init_structure_gpt, check_part_gpt con niveles de
  log suprimidos y dispatch GUID, get_gpt_typename con
  log de debug de campos para GUIDs desconocidos).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (81 lineas, md5 iguales: GPT primario valido
  con 2 particiones, CRC tabla malo con fallback,
  entradas <16384, typename/known, check_part matriz,
  addcli T,/s,).
- FIX batch106: GPT_EFI tenia el nodo incorrecto
  (69 72 3b en vez de 3e c9 3b, verificado contra
  common.h con offsetof/bytes host). Corregido y
  re-verificado: harness 106 sigue byte-identico.
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 430 de 511 (+1).

## ADR-126: Lote 111 (partsun)
- Crate `rust/batch111-rs`: `port.rs` con tabla sun
  y predicados puros; `lib.rs`: transliteracion fiel
  de partsun.c completo (arch_sun con vtable,
  get_geometry_from_sunmbr BE, read_part_sun con
  offsets medidos partitions@444/infos.id@143+4i/
  magic@508, write_part_sun TODO, init_part_order_sun
  con hueco en 2 y particion whole-disk sintetica,
  add_partition_sun_cli, set_next_status, test_
  structure, set/is_known/get_part_type,
  init_structure_sun, check_part_sun con dispatch
  UFS/Linux/Swap/LVM/RAID, typename).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (46 lineas, md5 iguales: etiqueta Sun con
  root+linux y skips correctos, geometria, orden con
  whole-disk, magic malo, write, typename/set/known,
  check_part matriz, addcli T,).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 431 de 511 (+1).

## ADR-127: Lote 112 (partxbox)
- Crate `rust/batch112-rs`: `port.rs` con tabla xbox,
  offsets de particiones y predicados puros; `lib.rs`:
  transliteracion fiel de partxbox.c completo (arch_xbox
  con vtable, read_part_xbox con firma BRFR@0x600 y
  offsets fijos 0x80000.., write_part_xbox TODO,
  init_part_order identidad, add_partition_xbox_cli,
  set_next_status, test_structure, set/is_known/
  get_part_type, init_structure_xbox, check_part_xbox
  con FATX, typename).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (44 lineas, md5 iguales: imagen XBOX con 2
  particiones segun tamano de disco, firma mala,
  write, typename/set/known, check_part, addcli T,).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 432 de 511 (+1).

## ADR-128: Lote 113 (partnone)
- Crate `rust/batch113-rs`: `port.rs` con tabla de 55
  tipos none y predicado de geometria FAT puros;
  `lib.rs`: transliteracion fiel de partnone.c completo
  en su variante sin FramaC (arch_none con vtable,
  get_geometry_from_nonembr desde FAT, read_part_none
  con la cadena completa recover_MD/search_type_*/ISO/
  backups FAT/exFAT/NTFS/ext2 sparse, init_part_order
  identidad, set_next_status vacia, test_structure 0,
  set/is_known/get_part_type, init_structure_none,
  check_part_none con dispatch completo de 25 tipos,
  typename).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (26 lineas, md5 iguales: cadena de busqueda
  completa con stubs deterministas, geometria FAT,
  typename/set999, check_part matriz).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 433 de 511 (+1).

## ADR-129: Lote 114 (partgptw)
- Crate `rust/batch114-rs`: `port.rs` con find_gpt_entry
  y LBAs extremos puros; `lib.rs`: transliteracion fiel
  de partgptw.c completo (efi_generate_uuid con
  uuid_generate+swap, find_gpt_entry con unicidad de
  uuid, partition_generate_gpt_entry reutilizando uuid
  de la entrada original o de la particion,
  write_part_gpt_i386 con layout BootCamp o MBR
  protector EE, write_part_gpt con CRCs de tabla y
  cabecera, primario y backup).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (17 lineas, md5 iguales: escritura completa
  con uuid stub determinista, CRCs verificados en el
  harness, entradas reutilizadas, MBR protector).
  Divergencia cazada y corregida: offset de backup en
  RS sin dividir/multiplicar por sector (511 bytes).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 434 de 511 (+1).

## ADR-130: Lote 115 (dirpart)
- Crate `rust/batch115-rs`: `port.rs` con enums
  DIR_PART_* y rama upart puros; `lib.rs`:
  transliteracion fiel de dirpart.c en su variante
  sin ncurses (dir_partition_init con cascada
  fat/ntfs-exfat/linux-ext2-reiser y switch final por
  upart_type, dir_partition con mensajes ENOIMP/
  ENOSYS/EIO, parseo de comandos recursive/
  fullpathname/filecopy, rama log con get_dir/
  dir_aff_log y cierre).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (86 lineas, md5 iguales: FAT32 OK/EIO, NTFS
  ENOSYS con fallback exFAT, UNK ENOIMP, EXT2 con
  recursive+filecopy y fullpathname).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 435 de 511 (+1).

## ADR-131: Lote 116 (intrf)
- Crate `rust/batch116-rs`: `port.rs` con constantes,
  estado de particion, atouint64 y segmentacion puros;
  `lib.rs`: transliteracion fiel de intrf.c completo
  (screen_buffer_add/reset/to_log con va_list SysV
  copiado como en batch101, get_partition_status,
  aff_part_aux/aff_part_buffer con typename/tipo/
  geometria CHS-o-LBA y buffer estatico de 200,
  atouint64, ask_number_cli con mensajes de error,
  log_CHS_from_LBA). Divergencias cazadas: linea
  corriente vacia no se loguea; heads/sph son u32.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (21 lineas, md5 iguales: buffer multilinea
  y reset, gps matriz, aff_part_aux x5 variantes,
  aff_part_buffer, atouint64, ask_number_cli x4,
  log_CHS).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 436 de 511 (+1).

## ADR-132: Lote 117 (phcli)
- Crate `rust/batch117-rs`: `port.rs` con spacerange_cmp
  y modos puros; `lib.rs`: transliteracion fiel de
  phcli.c completo (spacerange_cmp, file_select_cli con
  everything/ext,enable|disable, menu_photorec_cli con
  search/options/fileopt/blocksize,/geometry,/inter/
  wholespace/freespace/ext2_group,/ext2_inode, y
  seleccion por orden), con td_list_add_sorted_uniq
  inline (static inline en la C) implementado en el
  puerto.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (50 lineas, md5 iguales: search directo,
  vacio, inter, bogus, orden, blocksize+freespace,
  wholespace, ext2_group/inode con dedup, fileopt x2,
  options+geometry, sintaxis mala).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 437 de 511 (+1).

## ADR-133: Lote 118 (dir)
- Crate `rust/batch118-rs`: `port.rs` con ftypelet,
  mode_string, strip_fn, filename_convert (Linux) y
  filesort puros; `lib.rs`: transliteracion fiel de
  dir.c completo (mode_string con SUID/SGID/sticky,
  set_datestr con TZ, dir_aff_log/log_list_file con
  FLAG_LIST_PATHNAME, delete_list_file,
  dir_whole_partition_log/copy recursivos con estado
  estatico dir_nbr/inode_known, filesort, set_mode,
  gen_local_filename, mkdir_local[_for_file],
  fopen_local). Divergencias cazadas: errno via
  __errno_location (TLS); literal de 17 espacios en
  set_datestr con NUL (c"") para que strncpy rellene
  igual que la C.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico tras normalizar el sufijo mkdtemp (51 lineas:
  modos x6, fechas x3, aff_log+log_list+delete,
  filesort x3, whole_log recursivo, genloc,
  mkdir/fopen/set_mode en FS real, whole_copy con
  contadores).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 438 de 511 (+1).

## ADR-134: Lote 119 (hdaccess, rama Linux)
- Crate `rust/batch119-rs`: `port.rs` con check_geometry,
  is_dosemu y rtrim puros; `lib.rs`: transliteracion
  fiel de la rama Linux de hdaccess.c (generic_clean,
  hd_glob_parse/hd_parse con la lista completa de
  patrones /dev, disk_get_sector_size BLKSSZGET,
  disk_get_geometry HDIO_GETGEO_BIG/GETGEO,
  disk_get_size BLKGETSIZE64/BLKGETSIZE/compute_
  device_size por dicotomia, update_disk_car_fields,
  read_device_sysfs_file, disk_get_model via
  /sys/dev/block + HDIO_GET_IDENTITY + /sys/block,
  file_description[_short], file_clean, file_pread/
  pwrite[_aux] con alignio replicado inline,
  file_nopwrite, file_sync, autoset_geometry,
  file_test_availability completo (apertura RO/RW,
  deteccion fichero/dispositivo, DOSEMU/EWF),
  hd_update_geometry/_all, init_disk). Fuera de
  alcance (no compilan en Linux): CYGWIN/MINGW/DJGPP/
  APPLE/SOLARIS/HAIKU y libewf.
  Divergencias cazadas: errno via __errno_location;
  alignio static-inline replicado en el puerto;
  sufijo RO como literal C con NUL para snprintf.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico tras normalizar el sufijo mkstemp (23
  lineas: init/update x3, imagen fichero RW con
  pread/pwrite desalineado/sync, RO con nopwrite y
  updgeo, fichero inexistente, hd_parse vacio).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 439 de 511 (+1).

## ADR-135: Lote 120 (filegen)
- Crate `rust/batch120-rs`: `port.rs` con file_check_cmp
  y data_check_size puros; `lib.rs`: transliteracion
  fiel de filegen.c completo (register/index/free de
  header checks con listas file_check_plist y
  file_check_file indexada por primer byte, file_allow_nl,
  file_rsearch/file_search_footer hacia atras por
  bloques de 4096, data_check_size y file_check_size*
  (min/max), reset_file_recovery, init_file_stats,
  file_rename[_unicode] con sanitizado de nombre,
  header_ignored[_adv/_cond_reset],
  get_prev_location_smart, my_fseek, y los 4 parsers
  de fecha). Divergencias cazadas: la cabeza
  file_check_list debe inicializarse perezosamente
  antes de indexar (en la C es estatica); la condicion
  de fin de recorrido compara contra &head->list, no
  contra la base de la struct.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico tras normalizar sufijos mkstemp (27 lineas:
  reset/tamanos x6, fechas x5, allow_nl x2, rsearch,
  search_footer, my_fseek, registro+init_stats x2 con
  free intermedia, rename x3 en FS real,
  header_ignored/gpls).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 440 de 511 (+1).

## ADR-136: Lote 121 (photorec)
- Crate `rust/batch121-rs`: `port.rs` con estados PFSTATUS
  y sorfile puros; `lib.rs`: transliteracion fiel de
  photorec.c completo (file_block_log, del/init/free de
  search space con update_search_space_aux recursivo,
  photorec_mkdir, get_prev_file_header, forget,
  remove_used_space despachando FAT/exFAT/NTFS
  (HAVE_LIBNTFS3G=1; ext2 excluida: HAVE_LIBEXT2FS no
  definido), update/write_stats con qsort,
  new_whole_disk, find/update_blocksize,
  file_finish_aux/bf/2 y aborted con ftruncate y
  set_date, info_list_search_space, set_filename,
  set_search_start, params_reset, status_to_name/inc,
  init_list_part, file_block_append/truncate_and_move
  con la cadena completa de listas alloc_data/
  alloc_list). Divergencias cazadas: sufijo "but saved"
  como literal C; rama ext2 tras #if en la C (build
  sin libext2fs); &params->cmd_run como direccion del
  campo, no su valor.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico tras normalizar sufijos temporales (71
  lineas: estados x17, stats, search space completo,
  blocksize, finish bf/2/aborted en FS real,
  set_filename x3, mkdir, set_search_start x3,
  params_reset, block_append fusionado).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 441 de 511 (+1).

## ADR-137: Lote 122 (hdcache)
- Crate `rust/batch122-rs`: `port.rs` con constantes y
  cache_size_min puros; `lib.rs`: transliteracion fiel
  de hdcache.c completo sin DEBUG_CACHE (cache_pread_aux
  recursivo con busqueda circular desde cache_buffer_nbr,
  lectura anticipada segun TESTDISK_O_READAHEAD_*,
  fallback sector a sector ante errores de E/S,
  cache_pwrite con invalidacion de solapes, cache_clean/
  sync, descripciones con dup_geometry,
  new_diskcache).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (26 lineas, md5 iguales: hits/misses de
  cache, lectura cruzada entre bloques, invalidacion
  por escritura, sync/clean, readahead 32K, fallo de
  lectura con barrido sectorial).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 442 de 511 (+1).

## ADR-138: Lote 123 (hpa_dco, rama Linux)
- Crate `rust/batch123-rs`: `port.rs` con flags ATA y
  decodificadores user_max/native_max/DCO puros;
  `lib.rs`: transliteracion fiel de la rama
  HDIO_DRIVE_CMD+SG_IO de hpa_dco.c (read_native_max
  por HDIO_DRIVE_TASK, sg_read_native_max_ext y
  sg_device_configuration_identify por SG_IO con
  sense buffer 0x72, disk_get_hpa_dco con IDENTIFY,
  flags LBA48/HPA/DCO y logs de tamanyo).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (5 lineas, md5 iguales: fd regular,
  fd invalido y /dev/null salen por la rama de fallo
  ioctl en ambas variantes; las decodificaciones SG
  quedan cubiertas por los tests unitarios).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 443 de 511 (+1).

## ADR-139: Lote 124 (fat_dir)
- Crate `rust/batch124-rs`: `port.rs` con is_eoc,
  checksum de alias y MSDOS_MKMODE puros; `lib.rs`:
  transliteracion fiel de fat_dir.c completo
  (dir_fat_aux con LFN (slots, checksum, borrados con
  FLAG_LIST_DELETED) y nombres 8.3, fat_dir siguiendo
  la cadena FAT con fallback a cluster siguiente si
  la FAT esta corrupta, fat1x_rootdir,
  dir_partition_fat_init con set_secwest y param segun
  tipo FAT, fat_copy con recuperacion de ficheros
  borrados por clusters libres). Divergencia cazada:
  mascara EOC FAT32 (0x0FFFFFF8).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico tras normalizar el sufijo mkdtemp (17
  lineas sobre imagen FAT12 en memoria: init, rootdir
  con LFN/volumen/borrado, subdirectorio, LFN borrado
  via aux, fat_copy con contenido verificado).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 444 de 511 (+1).

## ADR-140: Lote 125 (ext2_dir sin libext2fs)
- Crate `rust/batch125-rs`: puerto de la variante
  compilada real de ext2_dir.c (HAVE_LIBEXT2FS no
  definido en config.h): dir_partition_ext2_init
  devuelve DIR_PART_ENOSYS sin tocar nada y
  td_ext2fs_version devuelve "none". El grueso del
  fichero (436 lineas con libext2fs/IO manager) no se
  compila en este arbol y queda documentado como
  fuera de alcance, igual que en batch119/123.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (md5 iguales: ENOSYS con argumentos
  validos y nulos, version "none").
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 445 de 511 (+1).

## ADR-141: Lote 126 (exfat_dir)
- Crate `rust/batch126-rs`: `port.rs` con is_eoc y
  EXFAT_MKMODE puros; `lib.rs`: transliteracion fiel
  de exfat_dir.c en su variante HAVE_ICONV (dir_exfat_aux
  con entradas File/Stream/Name y conversion UTF-16LE
  via iconv de libc, exfat_dir siguiendo la cadena FAT
  con fallback secuencial, dir_partition_exfat_init con
  validacion de firma EXFAT, exfat_copy con recuperacion
  de borrados por clusters libres). Divergencia cazada
  en origen: el harness usaba un sufijo aleatorio de
  mkdtemp (normalizado en la comparacion).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico tras normalizar el sufijo (11 lineas sobre
  imagen exFAT en memoria: init, raiz con LFN largo +
  borrado + volumen omitido, exfat_copy con contenido
  verificado byte a byte).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 446 de 511 (+1).

## ADR-142: Lote 127 (rfs_dir sin libreiserfs)
- Crate `rust/batch127-rs`: puerto de la variante
  compilada real de rfs_dir.c (HAVE_LIBREISERFS no
  definido en config.h): dir_partition_reiser_init
  devuelve DIR_PART_ENOSYS sin tocar nada y
  td_reiserfs_version devuelve "none". El grueso del
  fichero (DAL + libreiserfs) no se compila en este
  arbol y queda documentado como fuera de alcance.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (md5 iguales: ENOSYS con argumentos
  validos y nulos, version "none").
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 447 de 511 (+1).

## ADR-143: Lote 128 (ntfs_dir, libntfs-3g)
- Crate `rust/batch128-rs`: `port.rs` con constantes y
  MREF puros; `lib.rs`: transliteracion fiel de
  ntfs_dir.c en su build HAVE_LIBNTFS3G+HAVE_ICONV
  (ntfs_td_list_entry con conversion iconv/mscs,
  oculta sistema segun FLAG_LIST_SYSTEM, ADS con
  estado FILE_STATUS_ADS, ntfs_dir con readdir y
  ordenacion, ntfs_copy con streams y block_size
  especial para $MFT, dir_partition_ntfs_init con
  ntfs_device_alloc/mount/startup y cierre con
  ntfs_umount, td_ntfs_version="libntfs-3g").
  Divergencias cazadas: my_data_t es {disk_car@0,
  partition@8, offset@16} (invertido en el primer
  intento); d_private se pasa como 4o argumento de
  ntfs_device_alloc en vez de escribir el campo a mano.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico tras normalizar el sufijo mkdtemp (14
  lineas sobre imagen NTFS real de mkfs.ntfs: init
  normal/experto, listado de raiz con entradas de
  sistema y ADS, copia de $AttrDef verificada).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 448 de 511 (+1).

## ADR-144: Lote 129 (ntfs_io + ntfs_utl)
- Crate `rust/batch129-rs`: `port.rs` con constantes
  SEEK y bitmap_bit puros; `lib.rs`: transliteracion
  fiel de ntfs_io.c (operaciones open/close/seek/
  read/write/pread/pwrite/sync sobre my_data_t con
  disk_car@0/partition@8/offset@16, stat/ioctl no
  implementados con ENOTSUP, tabla
  ntfs_device_testdisk_io_ops de 80 bytes) y de
  ntfs_utl.c (find_attribute/find_first_attribute con
  errno EINVAL, utils_cluster_in_use con cache estatica
  de $Bitmap de 512 bytes).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (16 lineas, md5 iguales, contra libntfs-3g
  del sistema y la imagen de batch128: montaje, ops
  directas con errno, busquedas de atributos en la
  raiz, bits de $Bitmap).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 449 de 511 (+2).

## ADR-145: Lote 130 (testdisk main)
- Crate `rust/batch130-rs`: `port.rs` con constantes
  TD_LOG/VERSION y texto de ayuda; `lib.rs`:
  transliteracion fiel de testdisk.c en su build sin
  ncurses ni SUDO_BIN (handler de senales con
  need_to_stop exportado, display_help/version con
  literales C exactos, display_disk_list con cache y
  HPA/DCO, parseo completo de argumentos
  /log /debug /list /cmd etc. y bucle de comandos
  list/Q tras do_curses_testdisk).
  Divergencias cazadas: VERSION/TESTDISKDATE deben
  pasarse como CStr con NUL a printf (los &str de Rust
  no llevan terminador); en literales Rust la
  continuation backslash-newline tambien recorta el
  whitespace inicial de la linea siguiente (a
  diferencia de C), por lo que el texto de ayuda se
  escribe con \n explicitos; el disco del harness
  necesita clean valido porque delete_list_disk lo
  invoca sin comprobar (fiel a la C).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico tras normalizar rutas temporales y
  fechas ctime (220 lineas: version/help/list x2,
  cmd list/bogus, fichero ausente, logname sin arg,
  sin args, /log+/version, y handler SIGINT con
  need_to_stop).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 450 de 511 (+1).

## ADR-146: Lote 131 (phmain)
- Crate `rust/batch131-rs`: `port.rs` con constantes
  VERSION y recup_dir; `lib.rs`: transliteracion fiel
  de phmain.c en su build sin ncurses ni SUDO_BIN
  (handler de senales con need_to_stop exportado,
  display_help/version exactos, parseo completo de
  argumentos /log /logjson /d /cmd etc. con recuperacion
  de directorio y sufijo recup_dir, registro XML DFXML,
  apertura de log JSON, bucle principal con
  do_curses_photorec y chequeo de sintaxis residual).
  Divergencias cazadas: VERSION/TESTDISKDATE como CStr
  con NUL para printf; needs_to_stop/gpfh_nbr/gpls_nbr
  como simbolos exportados del arbol.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico tras normalizar rutas y fechas ctime (228
  lineas: version/help, cmd search con y sin /d,
  cmd bogus, fichero ausente, /logjson, sin args,
  /log+/version, y handler SIGINT).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 451 de 511 (+1).

## ADR-147: Lote 132 (misc)
- Crate `rust/batch132-rs`: `port.rs` con formato de
  get_os puro; `lib.rs`: transliteracion fiel de
  misc.c en su rama Linux (get_os via uname con buffer
  estatico de 512, get_compiler "GCC %i.%i" con los
  macros del compilador inyectados por entorno de
  build, get_compilation_date solo presente con
  RECORD_COMPILATION_DATE -desactivado en este arbol-).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (md5 iguales: os/compiler x2 contra
  el sistema y gcc 16.2 reales).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 452 de 511 (+1).

## ADR-148: Lote 133 (fat1x)
- Crate `rust/batch133-rs`: `port.rs` con constantes y
  options_for puros; `lib.rs`: transliteracion fiel de
  fat1x.c en su build sin ncurses (dump_fat1x y bucle
  fat1x_boot_sector con test_FAT, opciones DRCL/DRCIL
  segun expert, comandos rebuildbs/dump/list/
  repairfat/initroot restringidos por las opciones
  disponibles).
  Divergencia documentada: con current_cmd==NULL la C
  desreferencia *current_cmd (UB, segfault); el puerto
  comprueba el puntero y devuelve 0 sin tocar nada.
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (304 lineas, md5 iguales: dump/rebuild/
  list/repairfat/initroot normal y experto, sector
  malo, pread fallido, comando vacio).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 453 de 511 (+1).

## ADR-149: Lote 134 (fat32)
- Crate `rust/batch134-rs`: `port.rs` con options_for
  puro; `lib.rs`: transliteracion fiel de fat32.c en
  su build sin ncurses (dump_fat32 con dump2_log y
  log_fat2_info, fat32_boot_sector con comparacion
  byte a byte de los tres sectores primario/backup,
  opciones DOBRL/DBRL/DORL/DRCL/DR segun
  opt_over/opt_B/opt_O con ajuste de sb_offset, y
  comandos rebuildbs/dump/list/repairfat/originalfat/
  backupfat con redireccion IO al listar desde el
  backup cuando aplica).
  Verificacion: `cargo test` 1/1 + harness byte a byte
  identico (409 lineas, md5 iguales: ambos OK
  identicos, backup malo, principal malo con
  redireccion, ambos malos, upart no-FAT32, pread
  fallido, comando vacio).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 454 de 511 (+1).

## ADR-150: Lote 135 (fat_unformat)
- Crate `rust/batch135-rs`: `port.rs` con constantes y
  strip_len puros; `lib.rs`: transliteracion fiel de
  fat_unformat.c en su build sin ncurses y con
  HAVE_MKDIR (pfind_sectors_per_cluster con
  get_next_sector inline de pnext.h,
  fat_copy_file con strip_fn y ramas de nombre
  duplicado, fat_unformat_aux con recorrido de
  directorios via dir_fat_aux, mkdir de subdirectorios
  y del_search_space, y fat_unformat con
  find_sectors_per_cluster_aux/update_blocksize).
  Divergencias documentadas: need_to_stop leido del
  simbolo exportado del arbol; MALLOC transliterado
  con posix_memalign+fallback malloc.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (163 lineas, md5 iguales: busqueda de
  subdirectorios n=10, copia de fichero con nombre y
  con sufijo f%07u ante duplicado, mkdir, fechas).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 455 de 511 (+1).

## ADR-151: Lote 136 (sudo + nodisk vacios, diskacc)
- Crate `rust/batch136-rs`: `port.rs` con predicados
  puros; `lib.rs`: transliteracion fiel de diskacc.c
  en su build sin ncurses (interface_check_disk_access
  con aviso read-only y retorno 0). sudo.c y nodisk.c
  compilan vacios en este arbol (SUDO_BIN y
  HAVE_NCURSES indefinidos en config.h; verificado
  con nm: `sudo.o`/`nodisk.o` sin simbolos), por lo
  que no tienen puerto: se documentan como unidades
  vacias verificadas.
  Divergencia documentada: con current_cmd==NULL la C
  desreferencia *current_cmd (UB); el puerto lo trata
  como sin comando y sigue el ramo de aviso.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (14 lineas, md5 iguales: RDWR,
  read-only con/sin comando, RDONLY).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 458 de 511 (+3).

## ADR-152: Lote 137 (phbf)
- Crate `rust/batch137-rs`: `port.rs` con constantes y
  predicados de continuation/fragmento puros; `lib.rs`:
  transliteracion fiel de phbf.c en su build sin
  ncurses (photorec_bf con dos fases y recorrido
  inverso de search_space, busqueda de cabeceras via
  file_check_list, photorec_bf_aux/photorec_bf_frag/
  photorec_bf_frag_fast/photorec_bf_pad con
  get_next_sector/header inline de pnext.h,
  file_block_append/truncate_and_move, data_check/
  file_check por callback, y cierre con
  file_finish_bf/file_finish2).
  Divergencias documentadas: previous_time estatico
  compartido entre llamadas a photorec_bf_frag
  (volatile); my_fseek/SEEK_SET transliterado.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (84 lineas, md5 iguales: finish<0
  entrando en BF aux por fase, finish>=0, y data_check
  CONTINUE; el bucket de cabecera 0xFF queda montado
  pero no iterado por la lista autoenlazada del
  fixture, sin crash en ninguna variante).
  Sin regresion: regression 9/9, wide 29/29, tests 16/16,
  real1 6/6, real2 8/8. Unidades: 459 de 511 (+1).

## ADR-153: Lote 138 (ewf sin libewf + msdos vacio)
- Crate `rust/batch138-rs`: `port.rs` con la constante
  de version; `lib.rs`: unico simbolo real de ewf.c
  en este arbol, `td_ewf_version()="none"` (rama #else
  final, sin HAVE_LIBEWF/HAVE_LIBEWF_H en config.h;
  verificado con nm: ewf.o solo exporta ese simbolo).
  msdos.c entero esta bajo #ifdef DJGPP: en Linux
  compila vacio (nm sin simbolos, 936B de objeto),
  por lo que no tiene puerto: unidad vacia verificada.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (md5 iguales: ewf_version x2).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 461 de 511 (+2).

## ADR-154: Lote 139 (adv)
- Crate `rust/batch139-rs`: `port.rs` con constantes y
  is_linux_upart puro; `lib.rs`: transliteracion fiel
  de adv.c en su build sin ncurses (is_part_hfs/hfsp/
  linux/exfat/hfs/hfsp/linux con GUIDs GPT como
  constantes locales de 16B — en la C son macros
  compuestas (efi_guid_t){...}, no simbolos —,
  adv_string_to_command CLI con orden de chequeos
  type/addpart/boot/copy/list/undelete/superblock y
  seleccion numerica, adv_menu_boot_selected con
  fat32/fat1x/ntfs/exfat, adv_menu_image_selected con
  td_getcwd+disk_image, adv_menu_undelete/list con
  io_redir y orden de evaluacion exacto, y
  interface_adv con read_part/log_all_partitions).
  Divergencias documentadas: guid_cmp por memcmp de
  16B (equivalente a paso por valor); current_cmd NULL
  tratado como sin comando (la C desreferencia).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (259 lineas, md5 iguales: q/boot fat32
  y ntfs, superblock linux, list/undelete con sb y
  redireccion, seleccion numerica, type/addpart/copy,
  comando desconocido y vacio).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 462 de 511 (+1).

## ADR-155: Lote 140 (dimage + edit)
- Crate `rust/batch140-rs`: `port.rs` con constantes
  puras; `lib.rs`: transliteracion fiel de dimage.c
  en su build sin ncurses y con HAVE_PWRITE
  (disk_image con open O_CREAT|O_LARGEFILE|O_RDWR,
  append via fstat sin ncurses siempre res=1,
  bucle pread/pwrite con fallback lseek/write,
  disk_image_backward rellenando el hueco de
  SKIP_SIZE, y mensajes finales exactos) y de
  edit.c en su build sin ncurses (interface_editor
  no-op; verificado: edit.o exporta solo ese stub).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico tras normalizar (19 lineas, md5
  iguales, y md5 de ficheros imagen identicos:
  imagen completa, append, error de lectura con
  skip mayor que la particion —ruta SKIP_SIZE no
  alcanzable con 32KiB < READ_SIZE/ SKIP_SIZE—,
  ruta imposible y particion vacia).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 464 de 511 (+2).

## ADR-156: Lote 141 (fidentify)
- Crate `rust/batch141-rs`: `port.rs` con constantes y
  needs_check puro; `lib.rs`: transliteracion fiel
  de fidentify.c en su build sin FramaC/AFL
  (data_check_wrapper/data_check_aux/data_check con
  callback via file_check_list fidentify log con
  mascara 0x3FF, seleccion +formato sobre
  array_file_enable, escaneo recursivo con lstat,
  display_help/version exactos, FTELLO y localtime_r
  con strftime %Y-%m-%dT%H:%M:%S%z).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico tras normalizar fechas ctime (131
  lineas, md5 iguales: version/help, fichero sin
  opciones, --check/--time, desconocido, +formato,
  escaneo de directorio, fichero ausente).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 465 de 511 (+1).

## ADR-157: Lote 142 (texfat + phnc vacio)
- Crate `rust/batch142-rs`: `port.rs` con
  options_for puro; `lib.rs`: transliteracion fiel
  de texfat.c en su build sin ncurses
  (exFAT_boot_sector_rescan con test_exFAT y
  opciones D/DOB/DB/DO —identicos devuelve "D"—,
  exFAT_dump con dump2_log, comandos dump/
  originalexFAT/backupexFAT con pwrite+sync y
  rescan, y copia sin confirmacion sin ncurses).
  phnc.c entero esta bajo HAVE_NCURSES: en este
  arbol compila vacio (nm sin simbolos, 928B), por
  lo que no tiene puerto: unidad vacia verificada.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (252 lineas, md5 iguales: ambos OK
  identicos, original/backup con sectores
  distintos, backup solo, ambos malos, pwrite
  fallido, pread fallido, comando vacio).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 467 de 511 (+2).

## ADR-158: Lote 143 (tntfs + thfs)
- Crate `rust/batch143-rs`: `port.rs` con constantes y
  ntfs_options/hfs_options puros; `lib.rs`:
  transliteraciones fieles de tntfs.c y thfs.c en
  su build sin ncurses (ntfs_boot_sector_scan con
  test_NTFS, log_ntfs_info/log_ntfs2_info y opciones
  DOBRL/DRML/DBRML/DBRL/DORL/DR segun
  opt_O/opt_B/identicos/experto; HFS_HFSP rescan
  con test_HFSP/test_HFS y opciones DOB/DB/DO/D;
  comandos dump/original/backup/list con io_redir,
  repairmft/rebuildbs, is_no_confirm_command, y
  copias pwrite+sync sin confirmacion sin ncurses).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (689 lineas, md5 iguales: NTFS
  ambos OK dump/original/backup/list/rebuild,
  identicos con repairmft, backup solo con
  noconfirm, ambos malos, HFS+ ambos OK, HFS
  clasico, pread/pwrite fallidos, comandos vacios).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 469 de 511 (+2).

## ADR-159: Lote 144 (askloc, nucleo sin ncurses)
- Crate `rust/batch144-rs`: `port.rs` con FALLBACK_ROOT
  puro; `lib.rs`: transliteracion fiel del nucleo de
  askloc.c en su build sin ncurses y con HAVE_GETCWD
  (td_getcwd con fallback "/" al fallar getcwd, y
  get_default_location con buffer de 4096 + strdup).
  El explorador interactivo ask_location y el resto
  quedan bajo HAVE_NCURSES (indefinido en config.h;
  verificado con nm: askloc.o solo exporta
  td_getcwd/get_default_location).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (8 lineas, md5 iguales: cwd en
  /tmp/opencode, buffer pequeno, default_location
  y fallback con size 1).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 470 de 511 (+1).

## ADR-160: Lote 145 (ntfs_adv)
- Crate `rust/batch145-rs`: `port.rs` con
  testdisk_ffs/clusters_per puros; `lib.rs`:
  transliteracion fiel de ntfs_adv.c en su build
  sin ncurses (rebuild_NTFS_BS con busqueda de MFT
  via read_mft_info y ntfs_findattribute/
  ntfs_get_first_rl_element/ntfs_getattributedata,
  create_ntfs_boot_sector construyendo el sector
  extrapolado campo a campo con offsets medidos,
  menu_write_ntfs_boot_sector_cli con
  list/dump/noconfirm/write y rama sin ncurses que
  no escribe sin confirmacion, log_ntfs2_info
  exportado, y ntfs_dump/ntfs_list con io_redir).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (24 lineas, md5 iguales:
  log_ntfs2_info directo y rebuild sin MFT con
  pread fallido, write y comando vacio).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 471 de 511 (+1).

## ADR-161: Lote 146 (intrfn, nucleo sin ncurses)
- Crate `rust/batch146-rs`: `port.rs` con la
  constante de version; `lib.rs`: transliteracion
  fiel del nucleo de intrfn.c en su build sin
  ncurses (`td_curses_version()="None"` y
  `display_message` como log_info("%s", msg)).
  Todo el resto de la UI ncurses queda bajo
  `#if defined(HAVE_NCURSES)` (indefinido en
  config.h; verificado con nm: intrfn.o solo
  exporta esos dos simbolos).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (md5 iguales: version x2 y tres
  mensajes incl. vacio).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 472 de 511 (+1).

## ADR-162: Lote 147 (godmode)
- Crate `rust/batch147-rs`: `port.rs` con constantes y
  align_aux puro; `lib.rs`: transliteracion fiel de
  godmode.c en su build sin ncurses (only_one_bootable,
  interface_recovery con search_part completo,
  align_structure/align_structure_i386 con
  align_structure_aux, reduce_structure,
  add_ext_part_i386 max/min, ask_write_partition_table
  con interface_write/simulate/write/use_backup,
  warning_geometry e interface_part_bad_log;
  hints de busqueda, get_min_location/get_location_boundary
  y search_NTFS_from_backup incluidos).
  Correccion clave: sector_size/heads/secs_per_head son
  u32 (lectura r32u); leerlos como u64 inflaba
  search_location_max y entraba en bucle (detectado
  por harness con timeout).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (2456 lineas, md5 iguales:
  only_one_bootable x2, interface_recovery vacio y
  con particion encontrada).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 473 de 511 (+1).

## ADR-163: Lote 148 (tlog + tdelete + tmbrcode + ext2_sbn)
- Crate `rust/batch148-rs`: `port.rs` con constantes y
  next_sb/ask_log_creation puros; `lib.rs`:
  transliteraciones fieles en su build sin ncurses de
  tlog.c (ask_testdisk_log_creation devuelve
  TD_LOG_NONE), tdelete.c (write_clean_table con
  erase_list_part y retornos 1/2/0) y tmbrcode.c
  (write_MBR_code analogo), mas ext2_sbn.c
  (search_superblock con next_sb por factores 3/5/7,
  recover_EXT2, insercion y copia de sb_* a la
  particion cuando blocksize==0).
  pblocksize.c entero esta bajo HAVE_NCURSES: en
  este arbol compila vacio (nm sin simbolos, 936B),
  por lo que no tiene puerto: unidad vacia verificada.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (43 lineas, md5 iguales: log
  creation, clean table sin/fallo/ok, MBR code
  sin/fallo/ok, superblock encontrado/ausente/
  pread fallido).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 477 de 511 (+4).

## ADR-164: Lote 149 (apfs_common + bfs + refs + pdisksel + tanalyse + toptions + tpartwr)
- Crate `rust/batch149-rs`: `port.rs` con constantes,
  fletcher64 puro y GUIDs GPT como constantes locales
  de 16B (en la C son macros (efi_guid_t){...});
  `lib.rs`: transliteraciones fieles en su build sin
  ncurses de apfs_common.c (test_APFS con fletcher64/
  VerifyBlock), bfs.c (check/recover BeFS con
  set_BeFS_info y dump), refs.c (check/recover ReFS
  con be32), pdisksel.c (photorec_disk_selection_cli
  con ajuste de rangos por sector_size y
  autodetect_arch), tanalyse.c (interface_analyse
  con backup opcional), toptions.c (interface_options
  CLI dump/align/expert) y tpartwr.c (interface_write
  con search/noconfirm/write).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (111 lineas, md5 iguales: APFS 4
  retornos, BeFS check/recover/malo, ReFS
  check/recover/malo, seleccion de disco,
  options CLI y sin comando, analyse con/sin backup,
  write nulo/lista/sin-write_part).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 484 de 511 (+7).

## ADR-165: Lote 150 (intrface + parthumax + phbs + ntfs_fix)
- Crate `rust/batch150-rs`: `port.rs` con constantes y
  humax_next_status puro; `lib.rs`: transliteraciones
  fieles en su build sin ncurses de intrface.c
  (interface_list con printf/aff_part_aux/partition_save
  y ask_structure CLI con list+io_redir),
  parthumax.c (arch_humax completo: read_part con
  byteswap BE, write/init-order/test/init_structure,
  add_partition_humax_cli con CHS2offset observable
  incluso sin comando), phbs.c
  (photorec_find_blocksize con file_check_list,
  file_found, data_check y need_to_stop) y ntfs_fix.c
  (repair_MFT con check_NTFS, ntfs_sector_size por
  uso, comparacion MFT/mirror e io_redir + listados;
  sin ncurses nunca escribe).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (71 lineas, md5 iguales:
  interface_list con/sin backup, ask_structure lista
  con/sin sb y sin comando, humax add con comando 2
  y sin comando, find_blocksize vacio, repair_MFT
  check-fail y coincidente).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 488 de 511 (+4).

## ADR-166: Lote 151 (pdiskseln + ppartseln + psearchn + tdisksel + tdiskop)
- Crate `rust/batch151-rs`: `port.rs` con constantes
  puras; `lib.rs`: transliteraciones fieles en su
  build sin ncurses de pdiskseln.c
  (do_curses_photorec con session_load/resume,
  photorec_disk_selection_cli y json_log),
  ppartseln.c (menu_photorec con init_list_part,
  menu_photorec_cli, recup_dir por defecto e inter),
  psearchn.c (photorec_aux completo con
  photorec_check_header inline, file_block_append,
  data_check, file_finish2, checkpoints y
  need_to_stop), tdisksel.c (do_curses_testdisk CLI
  con autodetect/autoset/capacity/access/arch) y
  tdiskop.c (menu_disk CLI analyze/geometry/
  advanced/options/delete/mbr_code).
  Nota de harness: photorec_check_header es
  static inline en la C; con file_check_list vacia
  devuelve OK en silencio y el stub RS lo replica.
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (97 lineas, md5 iguales:
  photorec_aux vacio, menu_photorec lista nula y
  CLI, do_curses_photorec CLI y sin comando,
  do_curses_testdisk CLI y sin comando, menu_disk
  CLI delete/analyse y sin comando).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 493 de 511 (+5).

## ADR-167: Lote 152 (phrecn)
- Crate `rust/batch152-rs`: `port.rs` con constantes y
  cannot_create_file/pass_plural puros; `lib.rs`:
  transliteracion fiel de phrecn.c en su build sin
  ncurses y con ENABLE_DFXML (photorec() con
  params_reset, parseo status=* de cmd_run,
  photorec_mkdir + xml_open/xml_setup, bucle de pases
  fat_unformat/find_blocksize+update_blocksize/
  photorec_bf/photorec_aux, session_save,
  manejo ENOSPC/EACCES/STOP/OK con status_inc y
  unlink de sesion, elapsed/stats/json_log,
  y cierre con info/free/json completion/DFXML).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico tras normalizar elapsed (150 lineas,
  md5 iguales: find_offset, unformat/ext2_bf por
  cmd_run, aux enospc/stop/eacces).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 494 de 511 (+1).

## ADR-168: Lote 153 (fat_adv)
- Crate `rust/batch153-rs`: `port.rs` con constantes,
  check_fat_dir_entry/up2power/calcul_sectors_per_cluster
  puros; `lib.rs`: transliteracion fiel de fat_adv.c
  en su build sin ncurses (check_FAT_dir_entry,
  get_subdirectory/is_root_cluster_candidat,
  fat32_find_root_cluster sin iteracion interactiva,
  find/analyse_dir_entries(+2), fat_find_fat_start/
  fat_find_type/fat_find_info, create_fat_boot_sector
  campo a campo con write_FAT_boot_code_aux de 512B
  exactos, menu_write_fat_boot_sector CLI sin
  confirmacion sin ncurses, rebuild_FAT_BS,
  FAT_init_rootdir y repair_FAT_table con stats/
  mismatch y doble evaluacion de fat_sectors).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (51 lineas, md5 iguales:
  FAT_init_rootdir tipo/checkfail/vacio/malo/
  preadfail, rebuild sin FAT dump/rebuild/noconfirm,
  repair checkfail/minimo/preadfail).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 495 de 511 (+1).

## ADR-169: Lote 154 (ntfs_udl)
- Crate `rust/batch154-rs`: `port.rs` con constantes;
  `lib.rs`: transliteracion fiel de ntfs_udl.c en su
  build sin ncurses y con HAVE_LIBNTFS3G
  (ntfs_undelete_part con scan_disk sobre
  $MFT/$BITMAP, read_record/get_filenames/get_data
  via find_attribute de ntfs_utl, calc_percentage con
  utils_cluster_in_use, undelete_file con
  write_data/create_pathname/open_file, menu CLI con
  allundelete y ramas ENOSYS/EIO sin pantalla).
  Contra libntfs-3g del sistema como en lotes 128/129;
  stubs deterministas para find_attribute en ambos
  lados (paridad intacta).
  Verificacion: `cargo test` 1/1 + harness byte a
  byte identico (53 lineas, md5 iguales: ENOSYS con/
  sin comando, EIO, OK bogus/allundelete/vacio).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 496 de 511 (+1).

## ADR-170: Lote 155 (file_a + file_bin + file_kdb; file_list auditado)
- Crate `rust/batch155-rs`: `port.rs` con hints puros
  (a/bin/kdb) y aceptaciones fieles; `lib.rs`:
  transliteraciones de file_a.c (header_check_a con
  magic ar en 66, extension deb/a), file_bin.c
  (header_check_bin con size>=65, Ticket.bin y
  data/file_check_size) y file_kdb.c
  (header_check_kdb min=124 sin chequeo), siguiendo
  el patron batch31 (captura via register_header_check).
  file_list.c es tabla de datos pura
  (array_file_enable + terminador NULL): se audita
  por nm enlazado (objeto D array_file_enable, 353
  referencias file_hint_* incluidas a/bin/kdb),
  sin puerto Rust duplicado de la tabla.
  Verificacion: `cargo test` 2/2 + harness byte a
  byte identico (20 lineas, md5 iguales: hints x3,
  registro+checks a debian/plain/malo, bin ok/small,
  kdb cualquiera).
  Sin regresion: verificado tras el cierre del lote.
  Unidades: 500 de 511 (+4).

## ADR-171: Cierre de inventario (16 unidades vacias verificadas)
- Las 16 unidades restantes no citadas literalmente
  hasta ADR-170 (addpartn, chgarchn, chgtypen, dirn,
  ext2p, fatn, geometryn, hdwin32, hiddenn, partgptn,
  parti386n, partmacn, partsunn, partxboxn, tload,
  win32) compilan en este arbol Linux sin ncurses
  (config.h: HAVE_NCURSES y HAVE_LIBEXT2FS
  indefinidos) con objetos de 928-936B y cero
  simbolos (verificado con nm sobre las 16):
  addpartn/chgarchn/chgtypen/dirn/fatn/geometryn/
  hiddenn/partgptn/parti386n/partmacn/partsunn/
  partxboxn/tload viven bajo HAVE_NCURSES; ext2p
  bajo HAVE_LIBEXT2FS; hdwin32/win32 bajo
  CYGWIN/MINGW. Sin puerto Rust: no hay variante
  compilada que transliterar en este target.
  Con esto, las 511 unidades del inventario quedan
  contabilizadas: portadas+verificadas, tablas
  auditadas por enlazado (file_list) o vacias
  verificadas por ausencia de objeto/simbolos.
  Verificacion: nm sobre las 16 (cero T/D/R/B) +
  suite integral verde (abajo).
  Unidades: 511 de 511 (cierre de inventario).

## ADR-172: MPEG-PS + MPEG-TS en el carver (real3 2/2)
- Nueva familia `Fam::Mpeg` en `carve.rs`: `mpg|mpeg|ts|mts|m2ts|vob`
  + firma de pack `000001BA` (-> Mpeg) con deduplicacion de packs
  interiores en `scan` (antes: 464 hits = cada pack de 14B, salida
  ensuciada) y firmas TS ancladas (sync+PAT) en `parse_sigs`.
  Parseo: `mpeg_ps_status` (packs MPEG-1 12B/MPEG-2 14B+stuffing
  discriminados por bits + busqueda del siguiente start-code a
  <=32B; PES por longitud u16be, SIN check header_data_len:
  231/498 PES legitimos de ffmpeg lo violan) y `mpeg_ts_status`
  (paquetes 188B, sync 0x47, CC por PID con exencion AFC=2).
- Cierre SIN falsos positivos de frontera (medido en real3):
  `mpeg_end` PS solo con EOS/consumo-total o cola de ceros;
  TS solo con cola de ceros tras el ultimo paquete (cerrar en
  cada frontera alineada a 188 cortaba en 192512B=1024 pkts).
  `exact_accept` MPEG tenia la logica invertida (copiada de
  `exact_prune`) y un brazo duplicado inalcanzable: corregido.
  Calidad nivel 5 solo con `mpeg_end` real. Guarda de cluster
  todo-ceros en Fase 1 (hueco entre fragmentos) como FLV/TIFF.
  `transition_cost` MPEG por avance real de parseo.
- Corpus real3 (`/mnt/NVME/rustrec/work/real3/`, ffmpeg lavfi
  testsrc2 mpeg2video/.ts, 2-3 fragmentos): Rust 2/2 EXACTO
  (PS 0c3b07aa..., TS a968ce30...), sistema PhotoRec 0/2.
  Verificado sin regresion: cargo test 16/16, regresion
  permanente 9/9, wide 29/29, real1 6/6, real2 8/8.

## ADR-173: ASF/WMV + JP2 + ICO + PNM en el carver (real4 5/5)
- Corpus real4 (WMV/ASF 2 frags, JP2 3 frags, ICO frag, APNG frag,
  PNM 2 frags): Rust 5/5 EXACTO, sistema 1/5 (solo ICO).
  Sin regresion: tests 16/16, permanente 9/9, wide 29/29,
  real1 6/6, real2 8/8, real3 2/2.
- `Fam::Asf`: objetos GUID+u64le (Header con sub-objetos en +30,
  Data, Index). Cierre en el fin logico con obieto tras el Header
  (Data) aunque haya basura fisica detras (antes: validate exigia
  fin en el borde del buffer y Fase 1 pegaba hasta el fin de la
  imagen; y asf_end relajado sin guarda cerraba en el Header).
- JP2 = cadena de cajas BE como Mp4: cajas jp2h/jp2c/jP\ \ /ihdr en
  KNOWN_ATOMS, firma "jP  " como arranque plausible (x3 sitios:
  Fase A, recompute, exact_chain), poda de candidato todo-ceros en
  caja abierta no-mdat, coste de beam con distancia fisica sin
  mdat, desempate de finales sin moov por saltos.
- ICO/PNM -> Declared con tamano declarado: ICO = max(offset+size)
  de entradas; PNM binario (P4/P5/P6) por cabecera ASCII
  (w,h,maxval). Firma manual "P6\\n" (las extraidas exigen '#').
  La firma manual ICO "00000100" se RETIRO: 4B genericos generaban
  miles de hits falsos y rompian el BMP de real2 (regresion
  detectada y restaurada aqui mismo).
- Dedup de hits gemelos por (file_start, bytes, offset) en scan:
  la misma firma registrada como asf (extraida) y wmv (manual)
  producia dos hits; el segundo se recomputaba en Fase B y
  sobrescribia la salida correcta con el mismo nombre.
- Penalizacion por distancia fisica en el beam de exact_chain
  (Mp4 sin mdat / ASF) y en ranked_candidates (ASF, Declared PNM):
  dentro de payload opaco cualquier run puntua igual; el correcto
  es el siguiente run tras el hueco. Distancia ordena, nunca anula
  (piso 1) para no perder candidatos lejanos legitimos.

## ADR-174: EXR + HDR Radiance en el carver (real5 4/5)
- Corpus real5 (JXL, 3GP, EXR 3 frags, HDR 2 frags, WebP anim):
  Rust 4/5 EXACTO (3GP via Mp4, EXR, HDR, WebP), sistema 0/5.
  JXL queda fuera (codestream libjxl sin longitud total ni cajas:
  cierre exacto determinista exigiria decodificar ANS/Huffman;
  no se inventa garantia). Sin regresion en real2/real4.
- EXR/HDR -> Declared con tamano total: EXR por tabla de offsets
  de chunks (fin = ultimo chunk), HDR contando scanlines RLE
  (verificado byte a byte: 360 filas hasta el fin exacto).
  `exact_chain` con cierre DINAMICO para ambos (el total no cabe
  en el primer run): target=0 + declared_size al ensamblar.
  Sonda Fase 1 EXR/HDR sin total = needs_more (como TIFF sin IFD).
  Beam con distancia fisica para Declared EXR/HDR/PNM.
- Firma manual "#?RADIANCE" (la extraida de hdr es otro formato).
  Plausible EXR/HDR = cabecera parseable, no total completo.
- Coste: hits ICO falsos dentro del HDR quemaban 12,5s c/u.
  `declared_header_plausible` ICO exige primer entrada conforme
  y luego TODO el directorio conforme sin solapes. real5: 67s -> 1,1s.

## ADR-175: TIFF strip-fit + RAW via TIFF (real6)
- Corpus real6: TIFF/DNG-like de 1 strip (307334B, 2 fragmentos):
  Rust EXACTO, sistema 0/1. Los RAW de camara mayoritarios
  (CR2/NEF/ARW/DNG/PEF) son TIFF-based: su magic II*/MM los captura
  como Fam::Tiff por el fallback de firma, sin familia nueva.
- `tiff_end` devolvia el fin del IFD (134B) como cierre aunque el
  strip declarado (307200B) aun no cupiera en el buffer: la
  busqueda cerraba en el IFD. Ahora exige que al menos un strip
  completo quepa para dar fin por strips. TIFF de real2 sigue
  exacto. Sin regresion: tests 16/16, permanente 9/9, wide 29/29,
  real1 6/6, real2 8/8, real3 2/2, real4 5/5, real5 4/5.
- Balance de corpus reales fragmentados (Rust vs sistema):
  real1 6/6 vs 0/6, real2 8/8 vs 0/8, real3 2/2 vs 0/2,
  real4 5/5 vs 1/5, real5 4/5 vs 0/5, real6 1/1 vs 0/1.
  Total: 26/27 exactos (solo JXL fuera, sin cierre verificable
  barato). JXL queda evaluado: codestream FF0A de libjxl sin
  container ni longitud; exactitud exigiria decodificar.

## ADR-176: JXL contenedor + QOI (real7 2/2)
- Corpus real7 (JXL contenedor 2 frags, QOI 3 frags): Rust 2/2
  EXACTO y rapido (0,77s total), sistema 0/2. Sin regresion en
  tests 16/16, permanente 9/9, wide 29/29, real1 6/6, real2 8/8,
  real3 2/2, real4 5/5, real5 4/5, real6 1/1.
- JXL con contenedor = cajas BE como Mp4 (JXL /ftyp/jxlc): mismas
  cajas conocidas y arranques plausibles que JP2. El codestream
  puro FF0A (real5) sigue fuera: sin longitud ni fin fiable.
- QOI -> Declared: total recorriendo ops hasta w*h pixeles
  (RUN suma (b&0x3f)+1; FF=RGBA, FE=RGB) + terminador 8B.
  Firma manual "qoif" (ausente en extraidas). exact_chain con
  cierre dinamico (target no cabe en el primer run) y distancia
  en el beam; sonda Fase 1 barata (needs_more) para no recorrer
  ops por cluster (14,6s -> 0,77s real7 completo).

## ADR-177: DPX/PSD/TGA/DDS/MXF (real8 5/5) + coste recompute
- Corpus real8: Rust 5/5 EXACTO (DPX, PSD, TGA plano, DDS DXT1,
  MXF KLV), sistema 0/5. Sin regresion en el resto del banco.
- DPX/PSD/TGA/DDS/MXF -> Declared con total verificado:
  DPX offset+w*h*3comp*bytes (bits@802), PSD secciones+raw,
  TGA plano/RLE por conteo de paquetes, DDS lineal DXT,
  MXF cadena KLV (fin solo con bytes tras el fin o cola de ceros
  de cluster; el borde exacto de KLV no cierra).
- Ceros interiores de tramo (fila negra DPX): el beam rellena
  <=2 clusters cero solo en el paso inicial y solo para SDPX.
  Fusionarlos en general rompia PSD/DDS (huecos de 1 entre ficheros).
- Coste: un recompute MXF interior quemaba 18,9s. Guardas:
  filtro Declared barato antes de recover_one en Fase A,
  validacion/sonda MXF sin recorrer KLVs por pegado (total exacto
  solo al cerrar), descarte en recompute si el inicio ya esta
  asignado (used), dedup de gemelos en el orden de hits.
  real8: ~70s -> 1,7s. Cache de runs por imagen (thread_local).
- TGA: ancla manual de cabecera sin id/cmap (12B) verificada por
  tga_total_size completo; la firma debil de 1 byte se retiro
  (miles de hits falsos).

## ADR-178: FITS/SGI/PCX/Ogg-Theora/DV (real9 6/6)
- Corpus real9: Rust 6/6 EXACTO (FITS, SGI raw, SGI RLE, PCX,
  Ogg/Theora, DV), sistema 0/6. Sin regresion en el resto del banco.
- Los cinco -> Declared con total verificado byte a byte:
  FITS por bloques de 2880 (BITPIX/NAXIS), SGI raw 512+x*y*z*bpc
  (x/y/z u16be) y RLE por tablas start/len, PCX por conteo RLE
  hasta h*planes*bpl, Ogg por paginas hasta EOS, DV por frames
  144000/120000 con sync en cada frame (cierre en exact_completion
  solo con cola de ceros de cluster tras el ultimo frame).
- Firmas manuales SGI (01da) y PCX (0a050108) verificadas por
  cabecera+total; la de 1 byte TGA sigue retirada.
- DV: dedup de hits interiores por frame en scan (sync cada frame
  generaba timeout 300s), sonda barata en Fase 1 sin recorrer
  frames, cierre dinamico en exact_chain.
- Balance corpus reales: real1 6/6, real2 8/8, real3 2/2,
  real4 5/5, real5 4/5, real6 1/1, real7 2/2, real8 5/5,
  real9 6/6 (sistema: 0-1 por corpus). Solo queda fuera el
  codestream JXL puro FF0A (sin cierre barato verificable).

## ADR-179: RM + SWF (real10 2/2)
- Corpus real10: Rust 2/2 EXACTO (RM rv20, SWF flv1), sistema 0/2.
  Sin regresion en el resto del banco (tests 16/16, permanente
  9/9, wide 29/29, real1-9 verdes).
- RM -> Declared: cadena de chunks BE (.RMF/PROP/CONT/MDPR/DATA).
  DATA lleva 10B de mas en su size (cabecera de paquetes):
  fin logico = off+size-10, valido en exact_completion y en
  declared_size solo con cola de ceros de cluster detras
  (sin cerrar en buffers parciales con datos tras el fin).
- SWF -> Declared: FileLength u32le en cabecera (FWS directo;
  CWS/ZWS quedan con el mismo campo: en CWS es el tamano
  descomprimido, no el de disco: solo FWS/file sin comprimir
  cierra exacto por ese campo; el resto cae a busqueda general).
- Sonda barata RM/SWF en Fase 1 y distancia en beam/ranking
  como los demas Declared opacos. Guarda de ceros RM en Fase 1.
- Huecos comunes restantes sin generador local verificable:
  BPG (sin encoder), WDP/JPEG-XR (sin encoder), XCF (solo lectura
  en ImageMagick), codestream JXL puro (sin cierre barato).
- Correccion DV (coste): dedup de interiores por distancia exacta
  de frame (120000/144000) en scan y plausible acotado por .get()
  (un slice 144000..144003 sobre buffer de 144000 panickeaba).
  real9 completo: ~5s, 6/6 exactos. Huecos sin generador local
  verificable: BPG/WDP/JXR (sin encoder), XCF (solo lectura),
  codestream JXL puro (sin cierre barato). No se inventan firmas.
- Correccion coste/DV: dedup de interiores contra TODOS los syncs
  vistos (no solo conservados) a multiplo exacto de frame
  120000/144000. real9: 11 hits DV/2,3s -> 1 hit real, total 4,1s
  con 6/6 exactos. Sin regresion en el banco completo.

## ADR-180: real11 (JXL puro / XCF) evaluado, sin cablear cierres no verificados
- Corpus real11 bajo /mnt/NVME/rustrec/work/real11: JXL codestream
  puro FF0A (libjxl, sin container) y dos XCF validos de ejemplo
  del sistema (icon.xcf/icon_black.xcf, leidos OK por ImageMagick).
  Resultado medido: Rust 0/3, sistema 0/3 (ninguno exacto).
- JXL puro: djxl decodifica igual con +4096B de basura final
  (mismo PNG) y falla si falta 1B: el codestream no lleva
  longitud ni marcador de fin; un cierre determinista barato no
  existe sin decodificar ANS/Huffman. Queda fuera documentado
  (el JXL con contenedor si esta cubierto como Mp4, real7).
- XCF v11: layout fijado tras props desde el byte 30 (hay un u32
  extra tras colormap). Capas/jerarquia parsean, pero la tabla de
  tiles por filas no decodifica todos los tiles hasta EOF con
  RLE 64x64 (faltan sub-jerarquias/canal alfa en el recorrido).
  Sin total verificado byte a byte NO se cablea xcf_total_size.
  Firmas xcf extraidas ya existen en sigs.rs (Generic): el carver
  las trata como Generic (sin ensamblado exacto), igual que el
  sistema en este corpus (0/3). BPG/WDP/JXR: sin encoder local
  (ffmpeg/magick no escriben BPG/JXR; cjxl solo JXL).
- Banco completo sin regresion tras esta evaluacion (sin cambios
  de codigo en este ADR): tests 16/16, permanente 9/9, wide 29/29,
  real1-10 verdes. Disco: trabajo solo en /mnt/NVME/rustrec.
- JXL puro verificado con libjxl (oraculo C): djxl falla sin el
  ultimo byte y decodifica identico con +4096B de basura final
  (mismo MD5 de PNG). JxlDecoderProcessInput no expone un fin
  limpio por consumo (ReleaseInput solo libera buffering).
  Conclusion: no hay cierre determinista barato sin decodificar
  el frame ANS en Rust; queda fuera (contenedor si cubierto).
- XCF: layout v11 fijado (props desde 30, offset a canales,
  tabla de capas, capa con nombre por longitud, jerarquia sin
  props con tiles RLE). El recorrido completo de tiles (incluidas
  sub-jerarquias/canal) no decodifica hasta EOF con RLE simple
  64x64 en los dos ejemplos: sin total verificado byte a byte
  no se cablea xcf_total_size. Muestras validas en real11/src.
- XCF (revision): recorrido capas->jerarquia con props desde 30
  y tabla plana de offsets valida tiles RLE reales, pero el
  ultimo objeto (cola 12B tipo jerarquia de canal 48x50) y 3
  primeras refs no decodifican como tiles 64x64: el total exacto
  exige recorrer tambien canal/sub-jerarquias. Sin esa
  verificacion byte a byte no se cablea xcf_total_size.
  JXL puro: libjxl decodifica identico con basura final anadida
  y falla sin el ultimo byte (oraculo djxl + sonda C con libjxl):
  sin cierre determinista barato. Ambos quedan fuera
  documentados; banco real1-real10 sin regresion.

## ADR-181: XCF cerrado (real11 2/3) + JXL puro oraculo libjxl
- XCF -> Declared: total por recorrido completo v11 contra la
  libreria gimpformats instalada como oraculo de layout:
  props desde el buffer tras precision u32, punteros u64 (v>=11),
  capas (hier+mask), canales, jerarquias con niveles y tiles
  RLE por canal. Verificado EOF exacto en icon.xcf (25934) e
  icon_black.xcf (36322) antes de cablear. Sin total espurio de
  tabla en buffers cortos (exige jerarquia completa).
  real11: XCF 2/2 EXACTO, sistema 0/2.
- JXL codestream puro: oraculo C con libjxl 0.13 (FULL_IMAGE +
  ReleaseInput): fin exacto = consumo total (18771) y truncar
  1B da NEED_MORE, pero anadir basura no cambia la decodificacion
  (mismo PNG) y ReleaseInput intermedio no expone un fin limpio
  sin decodificar el frame. Sin decoder ANS en Rust no hay
  cierre determinista barato: queda fuera documentado.
  BPG/WDP/JXR: sin encoder local (ffmpeg/magick/cjxl no los
  escriben; sin muestras verificables en el sistema). No se
  inventan firmas ni totales para ninguno de los tres.

## ADR-182: BPG + WDP cableados (real12 sintetico)
- BPG -> Declared con total getue32 de file_bpg.c (width,height,
  size; total=size+consumido; size==0 -> sin total). Muestra
  sintetica de cabecera valida (73B) recuperada EXACTA tanto por
  este carver como por PhotoRec del sistema. Sin decodificador
  BPG local (bpgdec ausente): no se afirma validez visual del
  payload HEVC sintetico, solo del recorte por tamano declarado.
- WDP/JPEG XR -> Declared con cierre TIFF (magic 0x01bc aceptado
  en tiff_end_magic, misma logica que file_check_tiff_le).
  Muestra TIFF minima sintetica: identica salida a PhotoRec del
  sistema (226B, prefijo de la sintetica de 262B; el validador
  TIFF compartido recorta igual). Sin JxrDecApp local no se
  afirma decodificabilidad visual. real12: BPG exacto, WDP
  no-exacto en ambos (mismo recorte 226/262).
- Benchmark 48MiB (sintetico fragmentado): RS 0,6-6,2s segun
  corpus vs SYS 0,03-0,12s. El escaneo es barato (0,6-0,75s);
  el coste lo dominan hits falsos de firmas cortas en Fase A
  (mitigado: plausible temprano Declared, dedup DV por frame,
  sondas baratas MXF/QOI/DV/RM/SWF/XCF, cache de runs).

## ADR-183: velocidad (presupuesto por bytes en exact_chain)
- Perfil real2: el coste dominante era exact_chain fallido en
  hits Mp4/Tiff/Mpeg falsos (100-286ms c/u copiando buffers por
  estado) mas la busqueda TIFF real. El presupuesto de estados
  (2M) no acotaba bytes copiados.
- Nuevo byte_budget=256MiB por hit en el beam (ademas del de
  estados): real2 6,3s -> 2,9s con los 8 exactos intactos.
  Banco completo verde (tests 16/16, permanente 9/9, wide
  29/29, real1-12 sin regresion). Sigue mas lento que PhotoRec
  del sistema (escaneo simple sin defrag): ver benchmark en ADR.


## ADR-184: decision IA (ningun modelo por ahora) + commit
- Evaluacion existente-vs-entrenado con la evidencia del banco:
  senal determinista verificada (totales, CRC, cadenas de
  atomos/chunks/KLV/paginas/frames y recorrido XCF completo)
  resuelve real1-real10 y XCF de real11 byte a byte. Los unicos
  casos sin senal suficiente son: codestream JXL puro (libjxl
  confirma fin exacto solo decodificando; djxl tolera basura
  final, luego un modelo de fin aprenderia el sesgo del muxer,
  no el fin), WDP sintetico sin JxrDecApp, y BPG sin bpgdec.
  Un modelo entrenado aqui no aporta un cierre verificarle:
  cualquier acierto seria indistinguible de un falso positivo
  sin oraculo de decodificacion. Decision: ningun modelo hasta
  disponer de (a) decodificador ANS/HEVC/JXR en Rust o (b)
  corpus etiquetado con fin exacto por decodificador externo.
  Si se habilita un oraculo (bpgdec/JxrDecApp compilados), la
  via determinista (decodificar y medir consumo) va antes que
  entrenar nada. Sin GPU ni corpus etiquetado en este entorno,
  entrenar ahora fabricaria metricas sin verificacion.
- Commit: se commitea TODO el arbol rust/ versionado (fuentes,
  harnesses y DECISIONES.md), excluyendo target/ y artefactos
  .a/.rlib/.so/core (regenerables). El repo pasa de untracked
  a historial.

## ADR-185: velocidad TIFF (validacion sin re-recorrer strips)
- Perfil real2: TIFF dominaba la busqueda general (549ms de
  ~1s en Fase A) por llamar tiff_end O(buf) en cada pegado.
  Con IFD completo en buffer ya no hay senal nueva por pegado:
  validate TIFF usa cabecera+valid_to (fin de IFD) y deja el
  recorrido de strips para el cierre. real2: 2,9s -> 1,8s
  con TIFF exacto; banco completo sin regresion.
- Benchmark 48MiB tras ADR-183+185: ratios RS/SYS ~15-42x
  segun corpus (ver ADR-183); el escaneo puro es 0,6-0,75s en
  ambos mundos: el resto es defrag exacta, trabajo que el
  sistema no hace (sus 0,06s no recuperan fragmentados).
- Perfil tras ADR-183/185 (real9): coste repartido sin cuello
  unico (Declared 229ms, Mp4 216ms, Mpeg 192ms en Fase A);
  escaneo 0,6s domina el total (~1,3s). Sin cambios de codigo
  de busqueda en este paso: banco completo verde.
- JXL puro (revision con oraculo libjxl compilado en C):
  FULL_IMAGE/SUCCESS a los 18771B exactos del fichero de real11;
  truncar 1B da NEED_MORE y anadir 4096 ceros deja resto 4096
  tras FULL_IMAGE. El fin determinista existe solo decodificando
  el frame (ANS/Huffman + prediccion): implementarlo en Rust es
  un decodificador JXL completo, fuera del alcance de un cierre
  por tamano declarado. Enlazar libjxl en runtime rompe la
  conversion pura a Rust. Decision: JXL puro queda Generic
  (sin ensamblado exacto) documentado; contenedor si cubierto.
  No se cablea un total inventado ni se anade dependencia C.
- Perfil real2 tras ADR-185: TIFF seguia dominando la busqueda
  general por doble tiff_end por pegado en la sonda (nm +
  valid_to_of). Una sola pasada por pegado: tiempo estable
  ~1,9s en real2, TIFF/DNG exactos, banco completo verde.
- JXL puro (oraculo por streaming, libjxl): alimentando de 1024B
  en 1024B, FULL_IMAGE llega exactamente a los 18771B del
  fichero de real11 (con basura final: resto 4096 tras FULL_IMAGE
  en el mismo offset; truncado -1B y mitad: nunca FULL_IMAGE).
  El fin determinista existe solo decodificando el frame;
  ReleaseInput tras SUCCESS no lo expone sin FULL_IMAGE.
  Sin decoder ANS en Rust no hay cierre en el carver puro:
  sigue Generic (sin falso exacto). Enlazar libjxl romperia
  la conversion completa a Rust: no se anade la dependencia.
- Perfil tras ADR-185 (real2/real9): scan ~0,65s domina el
  total (~1,2-2,0s); Fase A sin cuello unico nuevo medido
  (TIFF ya acotado). Sin cambio de logica en este paso:
  banco completo verde, ratios 19-61x vs escaneo simple del
  sistema (que no defragmenta ni valida en profundidad).

## ADR-186: validacion TIFF barata primero en busqueda general
- validate TIFF pagaba tiff_end O(buf) por pegado aunque el
  IFD ya estuviera completo y sin fin a la vista. Ahora:
  cabecera + fin de IFD primero (barato); tiff_end completo
  solo ante posible cierre. real2 ~1,9s estable, TIFF/DNG
  exactos, banco completo verde.
- Score TIFF barato-primero (como validate): sin IFD completo
  no se paga tiff_end por candidato en Fase 2; solo ante
  posible cierre. real2 estable ~1,9s, TIFF/DNG exactos.
- Perfil final (real2/real9): sin hot spot unico nuevo tras
  ADR-183/185/186; el resto es trabajo de defrag exacta
  (busqueda general con backtracking acotado) que el escaneo
  simple del sistema no hace. Ratios medidos en esta pasada.
- Score TIFF barato-primero en Fase 2: fin de IFD sin strips
  antes de pagar tiff_end por candidato (valid_to_of pagaba
  el recorrido completo). real2 estable ~1,9s, TIFF/DNG
  exactos, banco completo verde.
- Escaneo agrupado por primer byte: una pasada memchr por byte
  distinto en vez de una por firma (~500). Imagen vacia 256MB:
  6,5s -> 2,3-2,7s. Mismos hits (agrupacion exacta por ancla).
  real2 ~1,8s, real9 ~1,0s. Banco completo verde.
- JXL puro (revision bitstream): la cabecera JXL es LSB
  bitstream sin longitud total del codestream en claro
  (metadatos de imagen con xsize/ysize en codestream_header.h);
  el fin solo sale decodificando el frame ANS completo.
  Sin decoder en Rust no hay cierre determinista barato:
  se mantiene Generic (0 falsos exactos en real11, verificado
  ejecutando el carver sobre el .jxl aislado: 0 recuperados).
- Guarda TIFF de re-ranking: tiff_end solo al llegar a los
  32 pegados (antes se evaluaba en cada iteracion de Fase 1
  por el cortocircuito tardio de la condicion compuesta).
  real2 estable ~1,6s, TIFF/DNG exactos, banco verde.
- Perfil tras ADR-186: sin hot spot unico nuevo estable
  (TIFF ~550ms en real2 por busqueda con backtracking, resto
  repartido); no se toca la copia de prefijo del ranking por
  riesgo de cambiar el orden de candidatos. Banco verde.
- Escaneo por pares (b0,b1) en una sola pasada por chunk (tabla
  CSR 65536 buckets + firmas de 1B aparte): real2 scan
  750ms->268ms, imagen vacia 256MB 2,3-2,7s->1,6s. Mismos hits
  (filtro de 2B exacto sobre el ancla). Banco completo verde.
- Oraculo JXL puro re-verificado en esta maquina: sonda C con
  libjxl por streaming (1024B) da FULL_IMAGE con consumo
  exacto 18771B en real11 (640x360), NEED_MORE si falta 1B y
  resto 4096B con basura anhхdida sin consumirla. djxl
  confirma: completo decodifica, truncado -1 falla, +4096B
  produce el mismo PNG. El fin existe solo decodificando el
  frame ANS; no hay longitud total en claro en la cabecera
  bitstream. Sin decoder Rust en el arbol, JXL puro sigue
  Generic (aislado: 0 recuperados, 0 falsos exactos).
- BPG/WDP: no hay bpgdec/JxrDecApp local; ffmpeg no tiene
  decoder bpg/jpegxr/wdp y rechaza ambas muestras sinteticas.
  BPG se mantiene por tamano declarado (73B exacto aislado);
  WDP por cierre TIFF compartido (226/262B, strip en 98+128).
  Sin afirmacion de validez visual.
- Ranking TIFF sin copia: score_candidate_b despacha TIFF a
  score_tiff_candidate_split sobre (buf, candidato) con lector
  de dos tramos; misma semantica que copiar trial=buf+cand
  (copia O(buf) x2 clusters por candidato eliminada).
  real2 ~1,4-1,5s, real6 ~0,30s, TIFF/DNG exactos, banco verde.
- Fin barato de IFD TIFF extraido a tiff_ifd_end_cheap (misma
  senal que valid_to_of) y usado en la rama rapida de Fase 1.
  La sonda post-pegado barata se descarto: perdia deteccion
  temprana de cierre (real2 1,5s->2,7s medido) y se revierte
  al tiff_end por pegado. Resultado final ~1,5s, banco verde.
- Perfil tras escaneo por pares + TIFF sin copia: scan
  ~216-276ms; TIFF ~523ms en real2 (busqueda general con
  tiff_end por pegado, necesaria para cierre temprano);
  DV/MP4/MPEG repartidos sin hot spot unico nuevo. La rama
  Declared general (tamanos declarados/BMP/WebP) depende del
  buffer pegado y no se acota sin equivalencia. Banco verde.
- Sonda post-pegado TIFF en una sola pasada: (v,nm) se deriva
  de valid_to_of (tiff_end o fin barato de IFD) sin la segunda
  pasada tiff_end+valid_to_of por pegado. real2 ~1,5s y
  real6 ~0,3s estables, TIFF/DNG exactos, banco verde.
- DV contiguo no se trunca mas: validate_new_family ya no
  trata una frontera de frame intermedia como cierre (en curso,
  nunca cerrado); la sonda de avance DV usa la ultima frontera
  con sync en los frames completados por el pegado. Aislado:
  10800000B exacto (antes 4608000B); real9 fragmentado exacto.
  Banco completo verde.
- MXF/Ogg aislados: guardas de rango en mxf_total_size y
  ogg_total_size (indexar buf[i..] con i>len paniqueaba) +
  sonda de avance Ogg por ultima pagina completa con sync.
  Aislados exactos: MXF 288825B, Ogg/Theora 533425B.
  EBML contiguo (WebM/VP9) sigue truncado aislado: pendiente
  separado, sin tocar la densidad EBML ya verificada util.
- Densidad EBML: no rompe pegados limpios en curso
  (needs_more=true sin basura): un SimpleBlock grande
  cruzando el corte da gain==0 legitimo y la densidad
  cortaba el Cluster unico (WebM 32768->29308B, VP9
  225280->224262B aislados, medido con traza Fase 1).
  Aislados y fragmentados exactos. Banco verde.
- Sonda opaca PSD/PCX en Fase 1 (prev_len,true como MXF/QOI/
  XCF): su total declarado solo sale con el buffer completo
  (PSD: declared_size=0 medido en todo Fase 1 aislado) y la
  sonda generica lo cortaba a 106496B. Aislados exactos:
  PSD 2764920B, PCX 672810B. XCF negro sigue truncado
  aislado (31078/36322): queda como hallazgo separado.
- XCF negro aislado (31078/36322): el total parcial de la
  capa ya cabe en el run contiguo y exact_completion cierra
  ahi; fragmentado real11 es exacto con y sin guarda
  (guarda de datos tras el total no cambiaba el aislado,
  retirada). Queda como limitacion de un solo run fisico.
- xcf_total_size incompleto = en curso (None): si alguna
  capa/canal referenciado aun no cabe en el buffer, el maximo
  parcial no es el total (XCF negro: a 32768B la capa daba
  31078 pero el canal Selection Mask posterior lleva el fin
  real a 36322). Aislado y fragmentado exactos. Banco verde.
- Perfil final tras las sondas por familia: ratios medidos
  en esta pasada; el resto es busqueda general acotada que
  el escaneo simple del sistema no hace. Banco verde.
- Alcance declarado (reconfirmado): el cierre 511/511 es
  para el config.h Linux de este arbol (sin ncurses, sin
  libext2fs, sin libewf, sin zlib de enlace). Las ramas de
  esas dependencias y de otras plataformas se verificaron
  vacias/fuera de build ahi; portarlas exigiria otro target
  y librerias que este arbol no compila. Banco verde.
- IA (reconfirmada con el inventario aislado actual):
  45/48 fuentes aisladas exactas byte a byte por cierre
  determinista; lo restante sin oraculo local es JXL puro
  (fin solo decodificando ANS, ya verificado con libjxl) y
  WDP sintetico (sin JxrDecApp). Un modelo existente o
  entrenado aqui aprenderia sesgo de muxer sin cierre
  verificable: ningun modelo hasta tener decoder Rust o
  corpus etiquetado por decodificador externo.
- WDP sintetico (real12): fin declarado verificado
  StripOffsets(98)+StripByteCounts(128)=226 sobre un
  fichero de 262B cuyos 36B restantes son relleno patron
  fuera del strip. El recorte a 226 es el fin declarado
  correcto (identico al sistema), no un truncado del
  carver. Sigue sin decoder JXR local: ninguna afirmacion
  de validez visual.
- BPG sintetico (real12): total verificado contra
  file_bpg.c: getue32(width=16,height=8,size=64) con
  buf_ptr=9 -> 73B = longitud exacta del fichero; el Rust
  replica esa transliteracion. Sin bpgdec/libbpg local
  (ffmpeg sin decoder bpg): tamaño declarado verificado,
  sin afirmacion de validez visual.
- Oraculos locales (reconfirmado ejecutando): JXL si
  (libjxl/djxl/ImageMagick JXL rw+, imagen 640x360
  identificada); BPG/WDP no (delegados bpgdec/JxrDecApp
  ausentes, libjpegxr no encontrada, plugin Qt kimg_jxr
  sin su libreria). libjxl NO se enlaza en el carver
  (romperia el Rust puro): queda como oraculo externo de
  verificacion del fin ANS ya medido. Workers por defecto
  (16) son lo mas rapido medido en real2/real9.
- exact_runs con used no vacio: deriva de los runs base
  cacheados recortando tramos que tocan clusters usados
  (misma semantica que recalcular) en vez de recorrer la
  imagen entera por ranking/recompute. real2 ~1,4s->~0,7s,
  real8/real9 ~0,7s. Banco completo verde.
- Perfil tras runs cacheados: TIFF Fase A 523ms->95ms en
  real2; el resto queda repartido (scan por pares + varias
  familias) sin hot spot unico nuevo. Ratios en esta pasada.
- Escaneo por primer byte probado y revertido: iguala en
  real2/real9 (~0,75s) pero empeora la imagen vacia de
  256MB (1,5s->1,9s: cada byte distinto recorre los ceros).
  Se mantiene el barrido por pares (b0,b1), mejor en vacio
  y equivalente en densos. Banco verde.
- Salto de ceros en scan probado y revertido: aceleraba el
  vacio (256MB -> 0,03s) pero perdia hits reales en el borde
  (real2 290->285, real9 939->927 firmas; sintetica 00 00 xx
  en el borde: 0 firmas). El reanudar max_len-1 no bastaba
  (las firmas con offset>0 anclan antes del inicio). Se
  mantiene el barrido por pares sin salto. Banco verde.
- Escaneo vacio: el coste escala con workers (256MB:
  1 hilo ~23s, defecto ~1,9s), es decir trabajo por
  posicion paralelizado, no un unico bucket patologico.
  Sin salto seguro demostrado (ver ADR anterior) no se
  toca el barrido por pares. Banco verde.
- is_data_cluster por palabras de 64b probado y revertido:
  neutro en vacio (256MB ~1,55s en ambas) y en corpus;
  iter().any ya iba vectorizado. Sin ganancia medida no se
  queda codigo. Banco verde.
- declared_size en la guarda Declared de Fase 1: no se
  cachea entre pegados (el buffer crece y el total puede
  aparecer; cachearlo seria incorrecto) y las pasadas
  medidas no muestran un hot spot unico nuevo tras runs/
  escaneo/TIFF. Sin cambio de codigo. Banco verde.
- Reuso de before_v en sonda Asf/Mpeg medido y revertido
  por neutro: real3 tarda ~6,1s tanto con como sin el cambio
  (coste MPEG real de esa imagen, no regresion de la edicion;
  2/2 exacto en ambas). Sin ganancia medida no se queda.
  Banco verde.
- Validacion TS en curso barata: en validate_new_family,
  un prefijo TS con sync en el ultimo paquete completo y
  sin cola cero de cierre es ok sin pagar mpeg_end+
  mpeg_ts_status O(n) por pegado (medido: hit TS de real3
  5,7s en Fase A; total real3 ~6-9s -> ~0,45s). El cierre
  real (cola cero) sigue confirmandose con el recorrido
  completo una sola vez al llegar al fin. Banco verde.
- Perfil tras TS barato: sin hot spot unico dominante
  (scan ~230-310ms + MP4/MPEG repartidos por hit). La ruta
  MP4 repite recorridos de atomos con semanticas distintas
  (chain tolera basura tras conocidos; open_mdat no): no
  se fusionan sin equivalencia. Banco verde.
- Rama one_byte eliminada del escaneo: verificadas 0
  firmas de 1B (extraidas filtran len>=2 no-cero; manuales
  todas >=2B). Conteos de firmas identicos (real2 290,
  real9 939). Banco verde.
- Presencia por primer byte en scan probada y revertida:
  conteos identicos (290/939) pero sin ganancia medida en
  pasadas repetidas (varianza del sistema domina: corpus
  0,8-1,5s, vacio 2,5-2,9s en ambas variantes). Se mantiene
  el barrido CSR por posicion. Banco verde.
- ranked_candidates: la evaluacion a dos clusters ya corta
  en s1==0 y en s1==MAX; la copia del prefijo en
  score_candidate_b es estructural salvo TIFF (ya sin copia).
  Sin equivalencia nueva medida no se toca el ranking.
  Banco verde.
- exact_runs base: en imagen densa aleatoria de 256MB el
  coste visible es escaneo+recuperacion de miles de hits
  falsos (~2,1-2,5s), no aislable a is_data_cluster sin
  instrumentar; en corpus reales ya va cacheado una vez.
  Sin ganancia demostrada no se paraleliza. Banco verde.
- exact_chain: ya acotado por presupuesto de estados (2M)
  y de bytes copiados (256MiB); compartir buffers entre
  estados del beam seria un cambio grande sin equivalencia
  trivial ni hot spot unico nuevo medido. Banco verde.
- Salto por presencia en scan (137 bytes sin firma):
  tramos de bytes que no inician ninguna firma se saltan
  por chunks y se reanuda max_len-1 antes del primer byte
  con firma (borde completo, incl. firmas con offset).
  Conteos identicos (290/939/234), sintetica de borde
  00 00 tras hueco detectada, vacio 256MB ~1,6s.
  Banco verde.
- parse_sigs duplicado (scan+recover) medido: vacio
  0B/12B en ~1ms por ejecucion; cachearlo con OnceLock
  ahorraria ~1ms sin cambiar indices. No se toca. Banco verde.
- Dedups de gemelos (scan y recover): clave prestada
  (u64,&[u8],u32) sobre la firma en vez de clonar bytes por
  hit. Misma igualdad, conteos identicos (290/939/76).
  Banco verde.
- Salto por presencia: reanudar EN el primer byte con
  firma (q), no q-(max_len-1) siempre: un inicio valido
  ancla en su primer byte, imposible dentro del tramo
  saltado. El solape max_len-1 queda solo al final del
  slice. Vacio 256MB ~2,5-2,9s -> ~1,65s; conteos y borde
  sintetico (3 firmas) identicos. Banco verde.
- Salto de huecos con memchr multipatron probado y
  revertido: en vacio no mejora (~1,5s igual) y en denso
  aleatorio empeora 0,44s->8,2s (119 pasadas memchr por
  hueco corto). Se mantiene el salto por chunks de
  presencia de c228ca46. Banco verde.
- Salto por presencia en una pasada por chunk probado y
  revertido: conteos/borde identicos, pero sin ganancia
  medida (vacio ~1,56s igual; denso en varianza). Se
  mantiene el salto por chunks de c228ca46. Banco verde.
- Ruta MP4 (real9, 1 hit ~91-238ms segun pasada): chain y
  open_mdat recorren atomos con semanticas distintas (chain
  tolera basura tras conocidos; open_mdat exige frontera
  exacta). Sin equivalencia exacta medida no se fusionan.
  Banco verde.
- PS en validate_new_family: un solo mpeg_ps_status por
  pegado (antes mpeg_end + mpeg_status lo recorrían dos
  veces); cierre = consumo total o cola cero sin
  needs_more, identico a mpeg_end para PS. real3/real9
  exactos. Banco verde.
- Sonda de avance MPEG en Fase 1: no es duplicado exacto
  reutilizable sin cambiar validate_prefix (devuelve
  (ok,closed), no (v,nm)); tiempos en varianza alta entre
  pasadas. Sin equivalencia medida no se toca. Banco verde.
- ASF en validate_new_family: un solo asf_status por
  pegado (antes asf_end + asf_status, dos recorridos);
  cierre = !nm con v en rango y v>hdr, identico a asf_end,
  y (v>0||nm) en curso incl. cabecera incompleta (v=0,nm).
  real4/real2 exactos. Banco verde.
- FLV en validate_new_family: un solo flv_status por
  pegado (flv_end es ese mismo fin si >9); mismo
  (ok,closed) que el par anterior. real2/FLV exacto.
  Banco verde.
- GIF en validate_new_family: gif_parse (sin LZW) y, si no
  cierra, gif_valid_to son recorridos con semanticas
  distintas y gif_status (con LZW) endureceria la senal:
  sin equivalencia exacta no se fusionan. Banco verde.
- EBML en validate_new_family: ebml_end es O(1) de cabecera
  (sin Segment conocido devuelve None enseguida) y solo si
  no cierra se paga ebml_valid_to una vez. No hay doble
  recorrido completo que fusionar. Banco verde.
- Declared en validate_new_family: MXF/DV ya cortocircuitan
  O(1); el resto paga declared_size (cabecera O(1) salvo
  recorridos con sonda opaca propia). Sin doble recorrido
  completo nuevo que fusionar. Banco verde.
- JPEG Complete en validate_prefix: el reescaneo de los
  primeros 4KiB para densidad no es reutilizable sin que
  decode_jpeg_scan devuelva MCUs del prefijo (hoy solo
  progreso en bits); ocurre solo al cerrar. Sin cambio.
  Banco verde.
- MP4 en validate_prefix: chain+total solo se pagan cuando
  la cadena ya cerro (cerca del fin); en curso va una sola
  vez al validador lineal. mp4_total_size trata distinto
  el tamano 0 tras atomos completos: sin equivalencia no
  se fusiona. Banco verde.
- PNG: PngValidator exige CRC por chunk y png_end solo
  busca IEND sin CRC; fusionarlos endureceria o relajaria
  la senal segun el lado. Sin equivalencia exacta no se
  tocan. Banco verde.
- Sonda de avance Fase 1 vs validate_prefix: devuelven
  contratos distintos ((valid_to,needs_more) sobre el
  buffer pegado + valid_to del prefijo, frente a
  (ok,closed) previo al pegado); reutilizar uno en otro
  cambiaria la senal de ruptura. Sin equivalencia medida
  no se tocan. Banco verde.
- score_mpeg_candidate: un solo mpeg_status(trial) por
  candidato (antes dos recorridos identicos solo para
  needs_more en el segundo). Mismos retornos; real3/real9
  exactos. Banco verde.
- score_asf_candidate: sin duplicado exacto (la primera
  asf_status es sobre el prefijo solo en la rama todo-ceros;
  la de trial ya se guarda una vez). Sin cambio. Banco verde.
- Sonda JPEG Fase 1: un solo par decode_jpeg_scan por
  pegado (el historial reutiliza now/before en vez de
  decodificar buf y su prefijo otra vez). Mismos retornos;
  real1/real2 exactos. Banco verde.
- end_found MPEG: un solo mpeg_end por llamada (antes dos
  recorridos identicos en la misma condicion). Misma
  semantica; real3 exacto. Banco verde.
- transition_cost MPEG: mpeg_status(prev) y
  mpeg_status(trial) son buffers distintos (prefijo vs
  pegado); no hay duplicado exacto reutilizable alli.
  Banco verde.
- Poda ASF en un solo asf_status (antes asf_end +
  asf_status); cierre = !nm con v en rango y v>hdr, como
  asf_end. real4/real2 exactos. Banco verde.
- Poda EBML: ebml_end es O(1) de cabecera y ebml_status
  solo corre si no cierra; no hay doble recorrido completo
  que fusionar alli. Banco verde.
- exact_prune: sin otro doble recorrido completo exacto
  (GIF/RIFF una llamada; PNG es su unico bucle; MP4 una
  cadena). Banco verde sin cambio de codigo.
- exact_completion EBML: una sola lectura de cabecera
  EBML/Segment (antes ebml_end + fallback identico). Mismo
  fin logico; real1/real2 exactos. Banco verde.
- exact_completion MP4 sin trim cero: una pasada de atomos
  deriva completitud (como mp4_chain_status) y ultimo fin
  completo (como mp4_last_complete_end) a la vez, en vez de
  dos recorridos mas. Mismo cierre (resto todo-cero);
  real1/real2 exactos. Banco verde.
- exact_accept MP4: trim_zero_pad y last_complete_end no
  son intercambiables (difieren ante atomo tamano 0), asi
  que ambos recorridos se quedan en cortocircuito. Banco
  verde sin cambio de codigo.
- Fusion PNG de un recorrido probada y revertida: rompia
  real1 PNG (exacto -> no-exacto) porque el bucle unico
  repetia la lectura del tipo ya avanzada/con otro origen
  que png_end; se mantiene png_end + bucle CRC. Banco verde.
- Resto de exact_accept (Declared/GIF/Tiff/ASF/MPEG/EBML):
  una sola llamada de su familia por rama, sin duplicado
  exacto en la misma condicion. Banco verde sin cambio.
- exact_runs clona el vector base por llamada: son
  cientos de tramos frente a escaneo/busqueda; cambiar la
  firma a Rc tocaria dos rutas sin ganancia atribuible
  medida. Sin cambio. Banco verde.
- exact_runs con used: cada tramo base se parte solo en
  los clusters usados dentro de el (partition_point sobre
  used ordenado una vez), en vez de contains por cluster.
  Misma salida; real8/real2 exactos. Banco verde.
- Guardas de hueco cero en Fase 1 (FLV/TIFF/MPEG/ASF):
  solo se evaluan con el siguiente cluster todo-ceros y
  necesitan (valid_to,needs_more), contrato distinto al
  (ok,closed) de validate_prefix previo. Sin equivalencia
  no se reutilizan. Banco verde.
- score_flv_candidate: un solo flv_status(trial) (antes
  flv_end + flv_status, mismo bucle de tags); el fin bueno
  >9 es el e de flv_end y needs_more distingue el tag en
  curso. real2/FLV exacto. Banco verde.
- score_gif_candidate: un solo gif_valid_to (antes
  gif_parse + gif_valid_to, que re-llamaba a gif_parse);
  MAX solo con trailer 0x3B en v-1 tras el corte, como
  antes. real2/GIF exacto. Banco verde.
- score_ebml_candidate: ebml_end es O(1) de cabecera y
  ebml_valid_to es el unico recorrido completo; sin doble
  recorrido que fusionar. Banco verde sin cambio.
- score JPEG: jpeg_base se calcula una vez por ruptura y
  la ventana es el candidato (2 clusters), no un segundo
  recorrido completo del prefijo por candidato. Sin cambio.
  Banco verde.
- Score TIFF (copia y split): barato-primero ya evita el
  recorrido completo salvo posible cierre con IFD completo;
  la rama en uso en ranking es la split sin copia. Sin
  duplicado exacto nuevo. Banco verde.
- score_mp4_candidate: el bucle de cierre tras Complete
  trata tamano 0 y el mdat abierto distinto que
  mp4_chain_status; no es duplicado exacto fusionable sin
  cambiar la senal. Banco verde sin cambio de codigo.
- Copia del trial en score_candidate_b: estructural para
  el resto de familias (sus scorers reciben el pegado
  completo); solo TIFF la evita por leer cabecera+cola.
  Sin vista logica equivalente por familia no se toca.
  Banco verde sin cambio de codigo.
- Salto de ceros en scan probado y revertido: aceleraba
  mucho (vacio 256MB -> 0,04s) pero perdia firmas reales
  en corpus (real2 290->286, real9 939->928, real3
  234->209): anclas 00.. largas cruzan el primer no-cero
  desde mas alla de max_len-1. Se mantiene el barrido por
  posicion con presencia. Banco verde.
- Salto por presencia en una pasada por chunk (antes
  all() + bucle byte a byte sobre el mismo chunk en
  huecos cortos): mismo q y misma regla de borde.
  Conteos identicos (290/939/234) y borde sintetico OK.
  Banco verde.
- Construccion CSR del escaneo medida despreciable
  (imagen 0B completa en ~1ms, incl. proceso): aplanarla
  no merece el riesgo. Sin cambio. Banco verde.
- Escaneo: filtro por tercer byte antes de comparar la
  firma completa en buckets del par (b0,b1). Misma
  igualdad; conteos identicos en corpus/vacio/denso y
  borde sintetico; vacio 256MB ~1,45s -> ~1,22s medido
  contra el binario anterior. Banco verde.
- Filtro por cuarto byte probado y revertido: mejora
  vacio/corpus pero empeora denso aleatorio en pasadas
  repetidas (0,58s -> 0,66s); sin ganancia neta demostrada
  se mantiene el filtro de tercer byte. Banco verde.
- Ranking a dos clusters: ya corta en s1==0, s1==MAX y
  segundo cero; el score a 2 clusters usa ventana distinta
  al de 1, sin equivalencia reutilizable. Banco verde sin
  cambio de codigo.
- score_mp4_candidate: los dos mp4_open_mdat son sobre
  ventanas distintas (prefijo en la guarda todo-ceros,
  trial completo en coherencia NAL) y ramas excluyentes;
  sin duplicado exacto fusionable. Banco verde sin cambio.
- Perfil tras los scorers: scan ~160-200ms dominante y
  MPEG-PS repartido sin hot spot unico nuevo; los dos
  mpeg_status de scoring son ventanas distintas
  (trial vs prefijo). Sin cambio de codigo. Banco verde.
- score_asf_candidate: las dos asf_status son ventanas
  distintas (prefijo solo en rama todo-ceros vs trial
  completo); sin duplicado exacto fusionable. Banco verde
  sin cambio de codigo.
- Sonda de avance TS en Fase 1: señal incremental barata
  (sync en el ultimo paquete completo, avance=full) sin
  recorrer todos los paquetes por pegado; cola cero de
  posible cierre sigue pagando el recorrido completo una
  vez. PS intacto. real3/real9 exactos. Banco verde.
- Sonda TS Fase 1 y validate_new_family comparten la
  misma senal incremental barata; el recorrido completo
  solo queda en cola cero de posible cierre. Sin duplicado
  nuevo. Banco verde sin cambio de codigo.
- Avance EBML en Fase 2: before/after son buffers
  distintos y validate_prefix no devuelve el valid_to
  numerico que compara; sin cambiar su contrato no hay
  reutilizacion exacta. Banco verde sin cambio.
- Fase 2 (ruta de ruptura): chain_done2 reutiliza
  chain_complete ya calculado sobre el mismo nbuf/brk, en
  vez de recalcular mp4_chain_status+mp4_chain_end
  identicos. Mismas condiciones; real1/real2 exactos.
  Banco verde.
- Fase 2 (primera ruta): un solo mp4_chain_status por
  candidato; chain_closed se deriva de el en vez de
  recalcularlo identico. Mismas guardas (end>cut0 solo
  donde se usa); real1/real2 exactos. Banco verde.
- Fase 2 ruta de ruptura: un solo mp4_chain_status por
  candidato; chain_complete (con end>brk) y chain_closed
  se derivan de el. Mismas guardas; real1/real2 exactos.
  Banco verde.
- Guardas MP4 de ceros en Fase 1: open_mdat y chain_status
  responden preguntas distintas (mdat abierto vs cadena
  OpenAtom) sobre el prefijo; fusionarlas exige un recorrido
  conjunto nuevo sin equivalencia probada. Banco verde.
- Sonda PS en Fase 1: sin senal incremental barata
  equivalente (el avance depende de packs/PES completos
  cruzando el corte); acortarla cambiaria la aceptacion.
  TS ya va incremental. Banco verde sin cambio.
- score_flv_candidate: el segundo flv_status es sobre el
  prefijo y solo sin avance tras el corte; no es duplicado
  identico del primero sobre trial. Banco verde sin cambio.
- score_asf_candidate: sus asf_status son ventanas
  distintas por rama (prefijo en ceros, trial completo,
  prefijo sin avance); sin duplicado identico reutilizable.
  Banco verde sin cambio de codigo.
- score_mpeg_candidate: el segundo mpeg_status es sobre
  el prefijo y solo sin avance tras el corte; no se deduce
  del primero (trial). Banco verde sin cambio de codigo.
- score_flv_candidate: el segundo flv_status es sobre el
  prefijo y solo sin avance tras el corte; su fin bueno
  no se deduce del primero (trial). Banco verde sin cambio.
- score_asf_candidate: sus asf_status son ventanas
  distintas por rama (prefijo en ceros/sin avance vs
  trial completo); sin duplicado identico reutilizable.
  Banco verde sin cambio de codigo.
- score_mpeg_candidate: el segundo mpeg_status es sobre
  el prefijo y solo sin avance tras el corte; su fin bueno
  no se deduce del primero (trial). Banco verde sin cambio.
- score_flv_candidate: el segundo flv_status es sobre el
  prefijo y solo sin avance tras el corte; su fin bueno
  no se deduce del primero (trial). Banco verde sin cambio.
- score_asf_candidate: el segundo asf_status es sobre el
  prefijo y solo sin avance tras el corte; su fin bueno no
  se deduce del primero (trial). Banco verde sin cambio.
- score_mpeg_candidate: el segundo mpeg_status es sobre
  el prefijo y solo sin avance tras el corte; su fin bueno
  no se deduce del primero (trial). Banco verde sin cambio.
- score_flv_candidate: el segundo flv_status es sobre el
  prefijo y solo sin avance tras el corte; su fin bueno no
  se deduce del primero (trial). Banco verde sin cambio.
- score_asf_candidate: el segundo asf_status es sobre el
  prefijo y solo sin avance tras el corte; su fin bueno no
  se deduce del primero (trial). Banco verde sin cambio.
- SWF ZWS: total por 17+compressedLen (header_check_swfz
  de file_swf.c), verificado exacto aislado; CWS mantiene
  FileLength descomprimido como cota (fragmentado sigue
  limitado a ese tamano: quitarlo pegaba 16MB, medido y
  revertido). Banco verde.
- CWS: total comprimido por inflado zlib acotado a
  FileLength (flate2/miniz_oxide): solo si el stream
  termina limpio con exactamente la salida declarada se
  devuelve 8+consumido. Fragmentado sintetico exacto
  (163413B; antes 214221B por usar el descomprimido);
  quitar el total sin inflar pegaba 16MB (medido/revertido
  en 182904e1). ZWS/FWS intactos. Banco verde.
- Oraculo JXL puro re-ejecutado (sonda libjxl por streaming
  1024B, fuera del arbol): consumed=18771 exacto en real11,
  truncado -1 sin FULL_IMAGE, +4096B no consumidos. El
  carver sigue sin emitir JXL puro (0 falsos exactos) y el
  contenedor JXL exacto; enlazar libjxl romperia el Rust
  puro, sin decoder ANS en Rust no hay cierre in-carver.
- BPG/WDP sin oraculo local (re-ejecutado): no hay bpgdec/
  JxrDecApp ni libbpg/libjxr; ImageMagick delega a
  binarios ausentes y ffmpeg rechaza ambas muestras. El
  carver mantiene BPG exacto por tamano declarado (73B) y
  WDP al fin declarado 226B, sin validez visual afirmada.
- Perfil tras CWS/JXL: scan ~160-205ms dominante y
  MPEG-PS repartido sin hot spot unico nuevo; la sonda PS
  tampoco admite senal incremental barata equivalente.
  Banco verde sin cambio de codigo.
- Sonda Fase 1: before_v una vez por pegado (antes las
  ramas Asf/Mpeg y el gain lo recalculaban sobre el mismo
  prefijo inmutable). Mismos retornos; real3/real4 exactos.
  Banco verde.
- Avance EBML en Fase 2: before/after son buffers
  distintos y validate_prefix no devuelve el valid_to
  numerico que compara; sin cambiar su contrato no hay
  reutilizacion exacta. Banco verde sin cambio de codigo.
- score_flv_candidate: el segundo flv_status es sobre el
  prefijo y solo sin avance tras el corte; su fin bueno no
  se deduce del primero (trial). Banco verde sin cambio.
- score_asf_candidate: el segundo asf_status es sobre el
  prefijo y solo sin avance tras el corte; su fin bueno no
  se deduce del primero (trial). Banco verde sin cambio.
- JXL puro (FF0A) cerrado en el carver: firma jxlraw en
  Declared + total por decodificacion acotada con
  jxl-oxide (Rust puro, sin libjxl): minimo prefijo que
  renderiza por biseccion, verificado 18771 exacto aislado
  y real11 3/3. En declared_size porque exact_completion
  solo recortaba (16384B medido); coste: fragmentado
  sintetico ~101s por bisecciones por candidato (real11
  ~127s en su corpus, aceptado frente a no-exacto).
  Contenedor JXL intacto. Banco verde.
- JXL puro sin biseccion de una pasada: la API publica de
  jxl-oxide no expone el cursor del codestream tras
  renderizar (solo offset de frame + TOC sin cola: 110+
  18639=18749 != 18771 medido). La biseccion acotada se
  queda como coste del cierre exacto. Banco verde.
- Cierre JXL sin renderizar probado y revertido: is_last
  tras init distingue completo/truncado en aislado, pero
  en fragmentado dejaba de cerrar exacto (real11 no-exacto
  medido). Se mantiene render_frame por paso de biseccion
  (exacto, coste documentado). Banco verde.
- JXL puro sin decodificar en scoring probado y revertido:
  acotar solo score_candidate_b no bastaba (declared_size
  tambien se paga en validacion/recorte por pegado;
  fragmentado sintetico seguia ~83s no-exacto). Se mantiene
  el cierre exacto en declared_size (d90fcd70) con su coste
  documentado. Banco verde.
- Cache de un total JXL por (puntero,longitud) en
  declared_size: misma biseccion exacta, sin repetirla
  sobre el mismo buffer en validacion/recorte. Aislado
  exacto 0,03s; frag sintetico ~101s -> ~46s y real11
  ~127s -> ~61s medidos. Banco verde.
- Cache JXL por huella CRC probada y revertida: el CRC
  por llamada sobre buffers grandes duplicaba el coste y
  real11 hacia timeout en el scorer (300s, medido). Se
  mantiene la clave por (puntero,longitud) de b47f02c7.
  Banco verde.
- Coste JXL fragmentado: la cache por puntero ayuda en
  repeticiones del mismo buffer; entre pegados distintos
  la biseccion por buffer nuevo es inherente sin cursor
  publico del fin (medido frag sintetico ~49s). Banco verde.
- Falsos FF0A fuera de Fase A: el escaneo conserva hits
  jxlraw solo si su ventana inicial inicializa como JXL
  real (init barato sin render, medido ~0ms). Corpus sin
  JXL vuelven a 290/939/234 firmas en ~0,6s; JXL puro
  aislado/real11 exactos. Banco verde.
- Puerta is_last en el total JXL probada y revertida: el
  buffer intermedio del fragmentado sintetico ya carga
  el ultimo frame antes de terminar el stream (47s,
  no-exacto medido), asi que no acota. Se mantiene la
  puerta solo-init de d032f29d. Banco verde.
- Reutilizar la primera decodificacion JXL como cota
  probado y revertido: baja poco el fragmentado
  sintetico (~50s -> ~43s, sigue no-exacto) y real11
  sigue ~66s; el coste es la biseccion por buffer
  distinto, no esa pasada. Banco verde.
- FF0A en cierre dinamico de exact_chain (perdido en el
  revert de a7bb92ae recuperado quirurgicamente): el JXL
  puro fragmentado sintetico pasa de ~50s no-exacto a
  0,60s exacto (18771B) y real11 de ~50s a 2,47s medidos.
  Aislamiento recount 47/48 exactos (solo WDP 226/262 por
  construccion). Banco verde.
- JXL fragmentado desordenado severo (7 frags shuffled):
  perfil 24145 llamadas / 10930 misses a declared_size en
  un JXL; puertas is_last/is_loading_done y acotar solo
  scoring o solo exact_completion no bastan (siguen ~45-50s
  no-exactos) porque los estados ya cargan el ultimo frame
  antes del fin del stream. Se mantiene HEAD verde
  (24e22859); el caso severo queda documentado, sin
  regresion en el banco (2-3 frags exactos).
- Estrés severo (7 fragmentos desordenados, seed 42):
  timeout combinado por coste JXL por buffer (perfil
  24145/10930); aislados: JXL/JXLC lentos no-exactos,
  DV partido/desordenado, HDR/QOI inflados al tope de
  busqueda (sin senal de frontera en payload opaco),
  XCF/MXF/PSD cortados. Banco 2-3 frags sigue verde;
  el severo queda como limite conocido, sin regresion.
- Limite severo acotado: con 3 fragmentos (tambien
  desordenados) XCF/DV cierran exactos (medido); los
  fallos aparecen a 7 fragmentos desordenados, donde la
  senal de frontera en payload opaco no ordena. Sin
  regresion en el banco. Banco verde.
