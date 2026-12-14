/* C API of the Rust port of `src/file_pfx.c` + `src/file_pgdump.c` + `src/file_plist.c` + `src/file_plr.c`. */
#ifndef BATCH45_RS_H
#define BATCH45_RS_H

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

extern const file_hint_t file_hint_pfx;
extern const file_hint_t file_hint_pgdump;
extern const file_hint_t file_hint_plist;
extern const file_hint_t file_hint_plr;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_pfx(void);
header_check_fn rust_anything_header_check_pgdump(void);
header_check_fn rust_anything_header_check_plist(void);
header_check_fn rust_anything_header_check_plr(void);
void rust_anything_register_header_check_pfx(file_stat_t *f);
void rust_anything_register_header_check_pgdump(file_stat_t *f);
void rust_anything_register_header_check_plist(file_stat_t *f);
void rust_anything_register_header_check_plr(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_pfx_obj;
extern const file_hint_t rust_anything_file_hint_pgdump_obj;
extern const file_hint_t rust_anything_file_hint_plist_obj;
extern const file_hint_t rust_anything_file_hint_plr_obj;

#endif /* BATCH45_RS_H */
