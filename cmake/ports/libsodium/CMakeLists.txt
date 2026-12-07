cmake_minimum_required(VERSION 3.25)

project(sodium C)

set(CMAKE_POSITION_INDEPENDENT_CODE ON)

set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")

set(include "${PROJECT_SOURCE_DIR}/src/libsodium/include")

configure_file(
  "${PROJECT_SOURCE_DIR}/builds/msvc/version.h"
  "${PROJECT_BINARY_DIR}/include/sodium/version.h"
  COPYONLY
)

file(GLOB_RECURSE sources "${PROJECT_SOURCE_DIR}/src/libsodium/**/*.c")

add_library(sodium STATIC ${sources})

target_include_directories(
  sodium
  PRIVATE
    "${PROJECT_BINARY_DIR}/include"
    "${PROJECT_BINARY_DIR}/include/sodium"
    "${include}"
    "${include}/sodium"
)

if(NOT MSVC)
  target_compile_options(
    sodium
    PRIVATE
      -fvisibility=hidden
      -fno-strict-aliasing
      -fwrapv
      -flax-vector-conversions
  )
endif()

target_compile_definitions(
  sodium
  PRIVATE
    SODIUM_STATIC=1
    _GNU_SOURCE=1
    CONFIGURED=1
    DEV_MODE=1
    HAVE_ATOMIC_OPS=1
    HAVE_C11_MEMORY_FENCES=1
    HAVE_CET_H=1
    HAVE_GCC_MEMORY_FENCES=1
    HAVE_INLINE_ASM=1
    HAVE_INTTYPES_H=1
    HAVE_STDINT_H=1
    HAVE_TI_MODE=1
)

if(APPLE OR CMAKE_SYSTEM_NAME STREQUAL "Linux")
  target_compile_definitions(
    sodium
    PRIVATE
      TLS=_Thread_local
      HAVE_CATCHABLE_ABRT=1
      HAVE_CATCHABLE_SEGV=1
      HAVE_CLOCK_GETTIME=1
      HAVE_GETPID=1
      HAVE_MADVISE=1
      HAVE_MLOCK=1
      HAVE_MMAP=1
      HAVE_MPROTECT=1
      HAVE_NANOSLEEP=1
      HAVE_POSIX_MEMALIGN=1
      HAVE_PTHREAD=1
      HAVE_PTHREAD_PRIO_INHERIT=1
      HAVE_RAISE=1
      HAVE_SYSCONF=1
      HAVE_SYS_MMAN_H=1
      HAVE_SYS_PARAM_H=1
      HAVE_WEAK_SYMBOLS=1
  )
endif()

if(APPLE)
  target_compile_definitions(
    sodium
    PRIVATE
      ASM_HIDE_SYMBOL=.private_extern
      HAVE_ARC4RANDOM=1
      HAVE_ARC4RANDOM_BUF=1
      HAVE_MEMSET_S=1
  )

  if(NOT IOS)
    target_compile_definitions(
      sodium
      PRIVATE
        HAVE_GETENTROPY=1
        HAVE_SYS_RANDOM_H=1
    )
  endif()
endif()

if(CMAKE_SYSTEM_NAME STREQUAL "Linux")
  target_compile_definitions(
    sodium
    PRIVATE
      ASM_HIDE_SYMBOL=.hidden
      HAVE_SYS_AUXV_H=1
      HAVE_SYS_RANDOM_H=1
  )
endif()

if(WIN32)
  target_compile_definitions(
    sodium
    PRIVATE
      _CRT_SECURE_NO_WARNINGS=1
      HAVE_RAISE=1
  )
endif()

if(CMAKE_SYSTEM_PROCESSOR MATCHES "^(x86_64|AMD64|amd64|x64)$")
  target_compile_definitions(
    sodium
    PRIVATE
      HAVE_CPUID=1
      HAVE_RDRAND=1
      HAVE_EMMINTRIN_H=1
      HAVE_PMMINTRIN_H=1
      HAVE_TMMINTRIN_H=1
      HAVE_SMMINTRIN_H=1
      HAVE_WMMINTRIN_H=1
      HAVE_AVXINTRIN_H=1
      HAVE_AVX2INTRIN_H=1
      HAVE_AVX512FINTRIN_H=1
  )

  if(NOT WIN32)
    enable_language(ASM)

    target_compile_definitions(
      sodium
      PRIVATE
        HAVE_AMD64_ASM=1
        HAVE_AVX_ASM=1
    )

    file(GLOB_RECURSE asm_sources "${PROJECT_SOURCE_DIR}/src/libsodium/**/*.S")

    target_sources(sodium PRIVATE ${asm_sources})
  endif()
endif()

if(CMAKE_SYSTEM_PROCESSOR MATCHES "^(arm64|aarch64|ARM64)$")
  target_compile_definitions(sodium PRIVATE HAVE_ARMCRYPTO=1)
endif()

if(CMAKE_C_BYTE_ORDER STREQUAL "BIG_ENDIAN")
  target_compile_definitions(sodium PRIVATE NATIVE_BIG_ENDIAN=1)
else()
  target_compile_definitions(sodium PRIVATE NATIVE_LITTLE_ENDIAN=1)
endif()

install(TARGETS sodium)

install(
  DIRECTORY "${include}/"
  DESTINATION include
  FILES_MATCHING
    PATTERN "*.h"
    PATTERN "private" EXCLUDE
)

install(FILES "${PROJECT_BINARY_DIR}/include/sodium/version.h" DESTINATION include/sodium)
