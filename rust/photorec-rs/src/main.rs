//! photorec-rs: carver de archivos en Rust puro.
//!
//! Hereda de PhotoRec (C, cgsecurity): firma + data_check por flujo, pero con
//! tres diferencias que cambian los resultados:
//!  1. Escaneo SIMD (memchr) sobre la imagen completa, en paralelo por worker.
//!  2. Las firmas se extraen de los 353 `file_*.c` originales (453 firmas).
//!  3. **Defragmentacion**: cuando un archivo se rompe en un salto de cluster,
//!     se busca el cluster siguiente en toda la imagen validando la estructura
//!     interna (marcadores JPEG, chunks PNG con CRC, atomos MP4/moov, muestras
//!     H.264 por SPS/PPS/sync frames) en vez de rendirse o pegar clusters falsos.
//!
//! Uso:
//!   photorec-rs <imagen> <dir_salida> [--cluster 4096] [--workers N] [--min-sig 3]

mod carve;
mod sigs;

use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 || args.iter().any(|a| a == "-h" || a == "--help") {
        eprintln!("Uso: photorec-rs <imagen> <dir_salida> [--cluster N] [--workers N]");
        eprintln!("  cluster: tamano de cluster/fragmento (def. 4096; la imagen se trata como cruda si 0)");
        return if args.is_empty() { ExitCode::from(2) } else { ExitCode::SUCCESS };
    }
    let image = PathBuf::from(&args[0]);
    let outdir = PathBuf::from(&args[1]);
    let mut cluster: u64 = 4096;
    let mut workers: usize = 0;
    let mut it = args.iter().skip(2).peekable();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--cluster" => cluster = it.next().and_then(|v| v.parse().ok()).unwrap_or(cluster),
            "--workers" => workers = it.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            other => eprintln!("aviso: argumento ignorado: {other}"),
        }
    }
    match run(&image, &outdir, cluster, workers) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(image: &PathBuf, outdir: &PathBuf, cluster: u64, workers: usize) -> io::Result<()> {
    let data = std::fs::read(image)?;
    std::fs::create_dir_all(outdir)?;
    let t0 = std::time::Instant::now();
    let hits = carve::scan(&data, workers);
    let recovered = carve::recover(&data, &hits, cluster, outdir);
    let dt = t0.elapsed().as_secs_f64();
    let mb = data.len() as f64 / 1e6;
    println!(
        "photorec-rs: {} firmas encontradas, {} archivos recuperados, {:.0} MB en {:.2}s ({:.0} MB/s)",
        hits.len(),
        recovered,
        mb,
        dt,
        mb / dt.max(1e-9)
    );
    Ok(())
}
