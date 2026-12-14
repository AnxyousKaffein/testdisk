/* C API of the Rust port of `src/file_vmdk.c` + `src/file_wad.c` + `src/file_wallet.c` + `src/file_wdp.c`. */
#ifndef BATCH64_RS_H
#define BATCH64_RS_H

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

extern const file_hint_t file_hint_vmdk;
extern const file_hint_t file_hint_wad;
extern const file_hint_t file_hint_wallet;
extern const file_hint_t file_hint_wdp;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_vmdk(void);
header_check_fn rust_anything_header_check_vmdk3(void);
header_check_fn rust_anything_header_check_wad(void);
header_check_fn rust_anything_header_check_wallet(void);
header_check_fn rust_anything_header_check_wdp(void);
void rust_anything_register_header_check_vmdk(file_stat_t *f);
void rust_anything_register_header_check_wad(file_stat_t *f);
void rust_anything_register_header_check_wallet(file_stat_t *f);
void rust_anything_register_header_check_wdp(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_vmdk_obj;
extern const file_hint_t rust_anything_file_hint_wad_obj;
extern const file_hint_t rust_anything_file_hint_wallet_obj;
extern const file_hint_t rust_anything_file_hint_wdp_obj;

#endif /* BATCH64_RS_H */
