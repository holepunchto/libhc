include_guard(GLOBAL)

if(WIN32)
  set(lib lib/sodium.lib)
else()
  set(lib lib/libsodium.a)
endif()

declare_port(
  "github:jedisct1/libsodium#79a59b7a0ace344ccf02e82e8609c88974e76a3b"
  sodium
  BYPRODUCTS ${lib}
  OVERLAY CMakeLists.txt
)

add_library(sodium STATIC IMPORTED GLOBAL)

add_dependencies(sodium ${sodium})

set_target_properties(
  sodium
  PROPERTIES
  IMPORTED_LOCATION "${sodium_PREFIX}/${lib}"
)

file(MAKE_DIRECTORY "${sodium_PREFIX}/include")

target_include_directories(
  sodium
  INTERFACE "${sodium_PREFIX}/include"
)

target_compile_definitions(
  sodium
  INTERFACE SODIUM_STATIC=1
)

if(CMAKE_SYSTEM_NAME MATCHES "Linux|Android")
  target_link_options(
    sodium
    INTERFACE -Wl,-z,noexecstack
  )
endif()
