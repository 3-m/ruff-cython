# parse_options: {"mode": "cython"}
cdef int takes_nothing()
cdef int takes_args(int a, double b)
cdef int takes_defaults(int a=1, double b=2.0)
cdef int takes_varargs(const char *format, ...)
cdef int abstract_parameters(int, double)
cdef int raises() except -1
cdef int maybe_raises() except? -1
cdef void always_checked() except *
cdef int translates_cpp() except +
cdef int translates_cpp_as() except +MemoryError
cdef int never_raises() noexcept
cdef void without_gil() nogil
cdef void with_the_gil() with gil
cdef int released_then_checked() nogil except -1
cdef int checked_then_released() except -1 nogil
