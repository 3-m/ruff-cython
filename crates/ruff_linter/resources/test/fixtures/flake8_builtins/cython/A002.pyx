# Python baseline case - should fire
def func(list):  # A002
    return list

# Cython cdef function case
cdef func_cdef(type):  # A002
    return type

# Cython cpdef function case
cpdef func_cpdef(dict):  # A002
    return dict

# Cython cdef class case
cdef class MyClass:
    def method(self, str):  # A002
        return str
    
    cpdef void cpdef_method(self, max):  # A002
        pass

# Negative case - no builtin shadowing
cdef void no_shadow(int x):
    pass


