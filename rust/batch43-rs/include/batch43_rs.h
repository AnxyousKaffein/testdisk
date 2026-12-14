/* C API of the Rust port of `src/file_par2.c` + `src/file_pcap.c` + `src/file_pcb.c` + `src/file_pct.c`. */
#ifndef BATCH43_RS_H
#define BATCH43_RS_H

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

extern const file_hint_t file_hint_par2;
extern const file_hint_t file_hint_pcap;
extern const file_hint_t file_hint_pcb;
extern const file_hint_t file_hint_pct;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_par2(void);
header_check_fn rust_anything_header_check_pcap(void);
header_check_fn rust_anything_header_check_pcb(void);
header_check_fn rust_anything_header_check_pct(void);
data_check_fn rust_anything_data_check_par2(void);
file_check_fn rust_anything_file_check_pct(void);
file_rename_fn rust_anything_file_rename_par2(void);
void rust_anything_register_header_check_par2(file_stat_t *f);
void rust_anything_register_header_check_pcap(file_stat_t *f);
void rust_anything_register_header_check_pcb(file_stat_t *f);
void rust_anything_register_header_check_pct(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_par2_obj;
extern const file_hint_t rust_anything_file_hint_pcap_obj;
extern const file_hint_t rust_anything_file_hint_pcb_obj;
extern const file_hint_t rust_anything_file_hint_pct_obj;

#endif /* BATCH43_RS_H */
