#ifndef HC_ARRAY_H
#define HC_ARRAY_H

#include <stddef.h>
#include <stdlib.h>

// Internal layout used by hc__array_grow_ to manipulate any HC__ARRAY.
typedef struct {
  void *buffers;
  size_t length;
  size_t capacity;
} hc__array_t;

// Declares a typed growable array. Use as a struct member:
//   HC__ARRAY(my_type_t) items;
#define HC__ARRAY(T) \
  struct { \
    T *buffers; \
    size_t length; \
    size_t capacity; \
  }

static inline void
hc__array_init(void *array) {
  hc__array_t *h = array;
  h->buffers = NULL;
  h->length = 0;
  h->capacity = 0;
}

static inline void
hc__array_destroy(void *array) {
  hc__array_t *h = array;
  free(h->buffers);
  h->buffers = NULL;
  h->length = 0;
  h->capacity = 0;
}

int
hc__array_grow_(void *array, size_t elem_size, size_t min_capacity);

#define hc__array_grow(array, min_capacity) \
  hc__array_grow_((array), sizeof(*(array)->buffers), (min_capacity))

#endif // HC_ARRAY_H
