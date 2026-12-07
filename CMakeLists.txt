cmake_minimum_required(VERSION 4.0)

find_package(cmake-cargo REQUIRED PATHS node_modules/cmake-cargo)
find_package(cmake-fetch REQUIRED PATHS node_modules/cmake-fetch)
find_package(cmake-ports REQUIRED PATHS node_modules/cmake-ports)
find_package(cmake-prelude REQUIRED PATHS node_modules/cmake-prelude)
find_package(cmake-test REQUIRED PATHS node_modules/cmake-test)

project(hc LANGUAGES C CXX VERSION 0.0.0)

fetch_package("github:holepunchto/libcompact")
fetch_package("github:holepunchto/libflattree")
fetch_package("github:holepunchto/liblexkey")
fetch_package("github:holepunchto/librocksdb")

find_port(libsodium)

add_crate()

target_link_libraries(
  hc_rust
  INTERFACE
    sodium
)

add_library_targets(
  hc
  HEADERS
    include/hc.h
    include/hc/array.h
    include/hc/buffer.h
    include/hc/core.h
    include/hc/crypto.h
    include/hc/db.h
    include/hc/export.h
    include/hc/hashes.h
    include/hc/head.h
    include/hc/keys.h
    include/hc/manifest.h
    include/hc/merkle_tree.h
    include/hc/store.h
    schema/hc_schema.h
  BASE_DIRS
    include
    schema
  FEATURES
    c_std_99
  SOURCES
    schema/hc_schema.c
    src/core.c
    src/crypto.c
    src/encodings/keys.c
    src/encodings/keys.h
    src/hashes.c
    src/init.c
    src/keys.c
    src/merkle_tree.c
    src/store.c
  LINK
    compact::<TYPE>
    rocksdb::<TYPE>
    PRIVATE
      flattree::headers
      lexkey::headers
      hc_rust
      sodium
  EXPORTS_FROM
    src/exports.json
  EXPORT OFF
)

add_test_subdirectory(test)
