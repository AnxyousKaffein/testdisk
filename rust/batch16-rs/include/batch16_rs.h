/* C API of the Rust port of `src/file_ecryptfs.c` + `src/file_edb.c` + `src/file_elf.c` + `src/file_emf.c`. */
#ifndef BATCH16_RS_H
#define BATCH16_RS_H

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

extern const file_hint_t file_hint_ecryptfs;
extern const file_hint_t file_hint_edb;
extern const file_hint_t file_hint_elf;
extern const file_hint_t file_hint_emf;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_ecryptfs(void);
header_check_fn rust_anything_header_check_edb(void);
header_check_fn rust_anything_header_check_elf(void);
header_check_fn rust_anything_header_check_elf32_msb(void);
header_check_fn rust_anything_header_check_elf64_lsb(void);
header_check_fn rust_anything_header_check_elf64_msb(void);
header_check_fn rust_anything_header_check_emf(void);
data_check_fn rust_anything_data_check_emf(void);
file_check_fn rust_anything_file_check_ecryptfs(void);
void rust_anything_register_header_check_ecryptfs(file_stat_t *f);
void rust_anything_register_header_check_edb(file_stat_t *f);
void rust_anything_register_header_check_elf(file_stat_t *f);
void rust_anything_register_header_check_emf(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ecryptfs_obj;
extern const file_hint_t rust_anything_file_hint_edb_obj;
extern const file_hint_t rust_anything_file_hint_elf_obj;
extern const file_hint_t rust_anything_file_hint_emf_obj;

#endif /* BATCH16_RS_H */
