# PLR0913: too-many-arguments
# Too many args - default is 5
def many_args(a, b, c, d, e, f):  # PLR0913
    pass

# Cython cdef
cdef void many_args_cdef(int a, int b, int c, int d, int e, int f):  # PLR0913
    pass

# Cython cpdef
cpdef many_args_cpdef(int a, int b, int c, int d, int e, int f):  # PLR0913
    pass

# Small function
def ok_args(a, b, c):
    pass

# Cython: cdef class
cdef class ArgumentCounter:
    cpdef void method_many_args(self, int a, int b, int c, int d, int e, int f):  # PLR0913
        pass
    
    cdef void cdef_method_many_args(self, int a, int b, int c, int d, int e, int f):  # PLR0913
        pass


cdef class BaseArgs:
    cpdef void method_many_args(self, int a, int b, int c, int d, int e, int f):  # PLR0913
        pass


cdef class DerivedArgs(BaseArgs):
    cpdef void method_many_args(self, int a, int b, int c, int d, int e, int f):
        pass  # no diagnostic
