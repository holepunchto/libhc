add_test_executables(
  core.c
  crypto.c
  keys.c
  manifest.c
  merkle_tree.c
  store.c
  WORKING_DIRECTORY "${PROJECT_SOURCE_DIR}"
  LINK
    hc::<TYPE>
    flattree::headers
)

set(BENCH OFF CACHE BOOL "Build the benchmarks")

if(BENCH)
  add_subdirectory(bench)
endif()
