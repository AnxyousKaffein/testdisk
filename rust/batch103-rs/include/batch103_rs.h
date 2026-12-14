/* C API of the Rust port of batch103 (dfxml). */
#ifndef BATCH103_RS_H
#define BATCH103_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdarg.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct file_recovery_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct file_recovery_struct file_recovery_t;

void *(*rust_anything_xml_open(void))(const char *, unsigned int);
void (*rust_anything_xml_set_command_line(void))(int, char *const *);
void (*rust_anything_xml_clear_command_line(void))(void);
void (*rust_anything_xml_close(void))(void);
void (*rust_anything_xml_push(void))(const char *, const char *);
void (*rust_anything_xml_pop(void))(const char *);
void (*rust_anything_xml_printf(void))(const char *, va_list);
void (*rust_anything_xml_out2s(void))(const char *, const char *);
void (*rust_anything_xml_out2i(void))(const char *, uint64_t);
void (*rust_anything_xml_add_DFXML_creator(void))(const char *, const char *);
void (*rust_anything_xml_setup(void))(const disk_t *, const partition_t *);
void (*rust_anything_xml_shutdown(void))(void);
void (*rust_anything_xml_log_file_recovered(void))(const file_recovery_t *);

#endif /* BATCH103_RS_H */
