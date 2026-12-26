cimport zeta  # I001
cimport alpha
cimport beta


# `cimport` is only allowed at module level, so the nested cases use `import`.
cdef void cdef_f():
    import zeta  # I001
    import alpha


cpdef void cpdef_f():
    import zeta  # I001
    import alpha


cdef class Imports:
    cdef void cdef_method(self):
        import zeta  # I001
        import alpha
