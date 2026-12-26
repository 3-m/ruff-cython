# Too many positional args - default is 5
def many_pos(a, b, c, d, e, f):  # PLR0917
    pass

# Cython cpdef
cpdef many_pos_cpdef(a, b, c, d, e, f):  # PLR0917
    pass

# Cython cdef
cdef many_pos_cdef(a, b, c, d, e, f):  # PLR0917
    pass

# Cython cdef class
cdef class MyClass:
    def many_pos_method(self, a, b, c, d, e, f):  # PLR0917
        pass

# With kwargs
def with_kwargs(a, b, c, d, e, *, f, g):
    pass

# Cdef function with many args
cdef cdef_many(p, q, r, s, t, u):  # PLR0917
    pass

# Cpdef function with many args
cpdef cpdef_many(x, y, z, w, v, u):  # PLR0917
    pass


cdef class BasePositional:
    cpdef many_pos(self, a, b, c, d, e, f):  # PLR0917
        pass


cdef class DerivedPositional(BasePositional):
    cpdef many_pos(self, a, b, c, d, e, f):
        pass  # no diagnostic
