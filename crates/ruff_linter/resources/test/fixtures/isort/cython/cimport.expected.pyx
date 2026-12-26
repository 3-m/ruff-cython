cimport alpha
cimport beta
cimport zeta  # I001


# `cimport` is only allowed at module level, so the nested cases use `import`.
cdef void cdef_f():
    import alpha
    import zeta  # I001


cpdef void cpdef_f():
    import alpha
    import zeta  # I001


cdef class Imports:
    cdef void cdef_method(self):
        import alpha
        import zeta  # I001
