from alpha cimport A, B
from beta cimport thing
from zeta cimport Z  # I001


# `cimport` is only allowed at module level, so the nested cases use `import`.
cdef void cdef_f():
    from alpha import A, B
    from zeta import Z  # I001


cpdef void cpdef_f():
    from alpha import A, B  # I001


cdef class FromImports:
    cdef void cdef_method(self):
        from alpha import A, B
        from zeta import Z  # I001
