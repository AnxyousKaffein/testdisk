/* C API of the Rust port of batch120 (filegen). */
#ifndef BATCH120_RS_H
#define BATCH120_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>
#include <stdio.h>
#include <time.h>

struct file_recovery;

void (*rust_anything_register_header_check(void))(unsigned int, const void *, unsigned int, void *, void *);
void (*rust_anything_free_header_check(void))(void);
void (*rust_anything_file_allow_nl(void))(struct file_recovery *, unsigned int);
uint64_t (*rust_anything_file_rsearch(void))(FILE *, uint64_t, const void *, unsigned int);
void (*rust_anything_file_search_footer(void))(struct file_recovery *, const void *, unsigned int, unsigned int);
int (*rust_anything_data_check_size(void))(const unsigned char *, unsigned int, const struct file_recovery *);
void (*rust_anything_file_check_size(void))(struct file_recovery *);
void (*rust_anything_file_check_size_min(void))(struct file_recovery *);
void (*rust_anything_file_check_size_max(void))(struct file_recovery *);
void (*rust_anything_reset_file_recovery(void))(struct file_recovery *);
void *(*rust_anything_init_file_stats(void))(void *);
int (*rust_anything_file_rename(void))(struct file_recovery *, const void *, int, int, const char *, int);
int (*rust_anything_file_rename_unicode(void))(struct file_recovery *, const void *, int, int, const char *, int);
void (*rust_anything_header_ignored_cond_reset(void))(uint64_t, uint64_t);
int (*rust_anything_header_ignored_adv(void))(const struct file_recovery *, const struct file_recovery *);
void (*rust_anything_header_ignored(void))(const struct file_recovery *);
void (*rust_anything_get_prev_location_smart(void))(const void *, void **, uint64_t *, uint64_t);
int (*rust_anything_my_fseek(void))(FILE *, long, int);
time_t (*rust_anything_get_time_from_YYMMDDHHMMSS(void))(const char *);
time_t (*rust_anything_get_time_from_YYYY_MM_DD_HH_MM_SS(void))(const unsigned char *);
time_t (*rust_anything_get_time_from_YYYY_MM_DD_HHMMSS(void))(const char *);
time_t (*rust_anything_get_time_from_YYYYMMDD_HHMMSS(void))(const char *);

#endif /* BATCH120_RS_H */
