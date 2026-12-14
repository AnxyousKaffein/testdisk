/* C API of the Rust port of `src/file_tar.c` + `src/file_tg.c` + `src/file_tivo.c` + `src/file_torrent.c`. */
#ifndef BATCH60_RS_H
#define BATCH60_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct file_hint_struct;
struct file_stat_struct;
struct file_recovery_struct;
typedef struct file_hint_struct file_hint_t;
typedef struct file_stat_struct file_stat_t;
typedef struct file_recovery_struct file_recovery_t;

extern const file_hint_t file_hint_tar;
extern const file_hint_t file_hint_tg;
extern const file_hint_t file_hint_tivo;
extern const file_hint_t file_hint_torrent;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_tar(void);
header_check_fn rust_anything_header_check_tg(void);
header_check_fn rust_anything_header_check_tivo(void);
header_check_fn rust_anything_header_check_torrent(void);
file_check_fn rust_anything_file_check_tivo(void);
void rust_anything_register_header_check_tar(file_stat_t *f);
void rust_anything_register_header_check_tg(file_stat_t *f);
void rust_anything_register_header_check_tivo(file_stat_t *f);
void rust_anything_register_header_check_torrent(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_tar_obj;
extern const file_hint_t rust_anything_file_hint_tg_obj;
extern const file_hint_t rust_anything_file_hint_tivo_obj;
extern const file_hint_t rust_anything_file_hint_torrent_obj;

#endif /* BATCH60_RS_H */
