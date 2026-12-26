# not-applicable(cdef, cpdef, cdef class): `__init__.pxd` is a declaration file, so RUF067 is not applied to it.

# An `__init__.pxd` only declares the package's C interface; it holds no import-time code.
ctypedef int counter_t

cdef class Extension:
    cdef int value
