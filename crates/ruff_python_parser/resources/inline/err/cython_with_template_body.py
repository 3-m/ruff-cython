# parse_options: {"mode": "cython"}
with template[T]:
    cdef void swap(T&, T&)
with template[T]:
    void first(T)
    void second(T)
