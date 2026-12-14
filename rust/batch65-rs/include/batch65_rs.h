/* C API of the Rust port of `src/file_wee.c` + `src/file_wim.c` + `src/file_win.c` + `src/file_wks.c`. */
#ifndef BATCH65_RS_H
#define BATCH65_RS_H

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

extern const file_hint_t file_hint_wee;
extern const file_hint_t file_hint_wim;
extern const file_hint_t file_hint_win;
extern const file_hint_t file_hint_wks;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_wee(void);
header_check_fn rust_anything_header_check_wim(void);
header_check_fn rust_anything_header_check_win(void);
header_check_fn rust_anything_header_check_wks(void);
header_check_fn rust_anything_header_check_wk4(void);
data_check_fn rust_anything_data_check_win(void);
file_check_fn rust_anything_file_check_wee(void);
void rust_anything_register_header_check_wee(file_stat_t *f);
void rust_anything_register_header_check_wim(file_stat_t *f);
void rust_anything_register_header_check_win(file_stat_t *f);
void rust_anything_register_header_check_wks(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_wee_obj;
extern const file_hint_t rust_anything_file_hint_wim_obj;
extern const file_hint_t rust_anything_file_hint_win_obj;
extern const file_hint_t rust_anything_file_hint_wks_obj;

#endif /* BATCH65_RS_H */
