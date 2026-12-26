cdef int optional(
    object value=*,
    int limit=?,
) nogil noexcept

cpdef annotated(
    value: int=*,
    int limit: int=?,
)

cimport cython
# Function declarations are kept together, but a decorated one is separated like a definition.
cdef int first(int n)
cdef int second(int n)
@cython.locals(total=cython.int)
cpdef int summed(int n)
cdef int third(int n)
