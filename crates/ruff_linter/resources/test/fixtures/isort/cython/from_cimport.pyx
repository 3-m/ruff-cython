from zeta cimport Z  # I001
from alpha cimport B, A
from beta cimport thing


# `cimport` is only allowed at module level, so the nested cases use `import`.
cdef void cdef_f():
    from zeta import Z  # I001
    from alpha import B, A


cpdef void cpdef_f():
    from alpha import B, A  # I001


cdef class FromImports:
    cdef void cdef_method(self):
        from zeta import Z  # I001
        from alpha import B, A
