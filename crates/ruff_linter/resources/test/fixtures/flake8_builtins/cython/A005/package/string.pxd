# A `.pxd` file is not a Python module, so it does not shadow the standard library.
# not-applicable(cdef, cpdef, cdef class): the diagnostic depends on the file path, not on the code in the file.
