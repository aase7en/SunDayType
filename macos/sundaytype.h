#ifndef SUNDAYTYPE_H
#define SUNDAYTYPE_H
#include <stdint.h>
char *sdt_convert(const char *input, uint32_t mode);
void sdt_free(char *value);
#endif
