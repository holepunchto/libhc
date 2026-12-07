foreach(bench IN ITEMS append append_batched)
  add_executable_target(
    bench_${bench}
    SOURCES
      ${bench}.c
    LINK
      hc::<TYPE>
    INSTALL OFF
  )
endforeach()
