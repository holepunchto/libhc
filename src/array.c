#include <stdlib.h>

#include "array.h"

int
hc__array_grow_(void *array, size_t elem_size, size_t min_capacity) {
  hc__array_t *h = array;
  if (h->capacity >= min_capacity) return 0;
  size_t new_capacity = h->capacity == 0 ? 8 : h->capacity * 2;
  while (new_capacity < min_capacity)
    new_capacity *= 2;
  void *new_buffers = realloc(h->buffers, new_capacity * elem_size);
  if (new_buffers == NULL) return -1;
  h->buffers = new_buffers;
  h->capacity = new_capacity;
  return 0;
}
