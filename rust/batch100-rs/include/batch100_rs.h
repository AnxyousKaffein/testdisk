/* C API of the Rust port of batch100 (hpa_dco/sessionp/json_log). */
#ifndef BATCH100_RS_H
#define BATCH100_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdarg.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct alloc_data_s;
struct ph_param;
struct ph_options;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct alloc_data_s alloc_data_t;

void (*rust_anything_disk_get_hpa_dco(void))(int, disk_t *);
int (*rust_anything_session_load(void))(char **, char **, alloc_data_t *);
int (*rust_anything_session_save(void))(const alloc_data_t *, const struct ph_param *, const struct ph_options *);
long long (*rust_anything_regular_session_save(void))(const alloc_data_t *, struct ph_param *, const struct ph_options *, long long);
int (*rust_anything_json_log_open(void))(const char *);
void (*rust_anything_json_log_session_start(void))(const struct ph_param *, const char **, int);
void (*rust_anything_json_log_disk_info(void))(const struct ph_param *);
void (*rust_anything_json_log_partition_info(void))(const struct ph_param *);
void (*rust_anything_json_log_cli_params(void))(const struct ph_param *, char *const *, int);
void (*rust_anything_json_log_session_resume(void))(const struct ph_param *, const char *, const char *, int);
void (*rust_anything_json_log_progress(void))(const struct ph_param *, unsigned int, uint64_t);
void (*rust_anything_json_log_completion(void))(const struct ph_param *, const char *);
void (*rust_anything_json_log_handler(void))(unsigned int, const char *, va_list);
void (*rust_anything_json_log_cleanup(void))(const struct ph_param *);

#endif /* BATCH100_RS_H */
