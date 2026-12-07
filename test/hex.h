#ifndef HC_TEST_HEX_H
#define HC_TEST_HEX_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static inline bool
hc_test_equals_hex(const uint8_t *buf, size_t len, const char *hex) {
  if (strlen(hex) != len * 2) return false;

  for (size_t i = 0; i < len; i++) {
    unsigned int byte;
    if (sscanf(&hex[i * 2], "%2x", &byte) != 1 || buf[i] != byte) return false;
  }

  return true;
}

#endif // HC_TEST_HEX_H
