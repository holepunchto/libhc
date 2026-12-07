#include <sodium.h>

#include "hc.h"

static int initialized = 0;

int
hc_init(void) {
  if (initialized) return 1;

  if (sodium_init() < 0) return -1;

  initialized = 1;
  return 0;
}
