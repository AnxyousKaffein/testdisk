//! Puerto Rust de `phbf.c` (build sin ncurses):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// READ_SIZE de `phbf.c`.
pub const READ_SIZE: usize = 1024 * 512;
/// sizeof(file_recovery_t).
pub const FILE_RECOVERY_SIZE: usize = 2216;

/// bf_status_t.
pub const BF_OK: i32 = 0;
/// BF_STOP.
pub const BF_STOP: i32 = 1;
/// BF_EACCES.
pub const BF_EACCES: i32 = 2;
/// BF_ENOSPC.
pub const BF_ENOSPC: i32 = 3;
/// BF_FRAG_FOUND.
pub const BF_FRAG_FOUND: i32 = 4;
/// BF_EOF.
pub const BF_EOF: i32 = 5;
/// BF_ENOENT.
pub const BF_ENOENT: i32 = 6;
/// BF_ERANGE.
pub const BF_ERANGE: i32 = 7;

/// pstatus_t.
pub const PSTATUS_OK: i32 = 0;
/// PSTATUS_STOP.
pub const PSTATUS_STOP: i32 = 1;
/// PSTATUS_EACCES.
pub const PSTATUS_EACCES: i32 = 2;
/// PSTATUS_ENOSPC.
pub const PSTATUS_ENOSPC: i32 = 3;

/// Condicion de continuation de `photorec_bf_pad`:
/// `offset_error > offset_error_tmp + nbr/2*blocksize`.
pub fn pad_continues(offset_error: u64, offset_error_tmp: u64, nbr: u32, blocksize: u32) -> bool {
    offset_error > offset_error_tmp + (nbr as u64 / 2) * blocksize as u64
}

/// Condicion de fragmento en `photorec_bf_pad`:
/// `offset_error/blocksize*blocksize >= file_offset/blocksize*blocksize + 2*blocksize`.
pub fn frag_found(offset_error: u64, file_offset: u64, blocksize: u32) -> bool {
    let bs = blocksize as u64;
    offset_error / bs * bs >= file_offset / bs * bs + 2 * bs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote137() {
        assert_eq!(READ_SIZE, 512 * 1024);
        assert_eq!(FILE_RECOVERY_SIZE, 2216);
        assert!(pad_continues(60000, 0, 200, 512));
        assert!(!pad_continues(1000, 0, 10, 512));
        assert!(!pad_continues(1000, 0, 200, 512));
        assert!(frag_found(4096, 0, 512));
        assert!(!frag_found(512, 0, 512));
    }
}
