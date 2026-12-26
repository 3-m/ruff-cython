# E252: missing-whitespace-around-parameter-equals

# Python baseline
def f(x: int=1):  # E252
    pass

def g(x: int = 1):
    pass

# cdef function with Python annotations
cdef int h(x: int=1):  # E252
    return x

# cpdef function with Python annotations
cpdef int i(x: int=1):  # E252
    return x

# cdef class
cdef class C:
    cdef int x
    
    def method(self, a:int=1):  # E252
        return a
