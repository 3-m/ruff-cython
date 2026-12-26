# cython: boundscheck=False

# Python baseline: commented-out assignment
# x = 1
# ^ ERA001

# Negative case: real comment
# This is just a regular comment

# cdef function with commented code
cdef int cdef_func(int a, int b):
    # x = 2
    # ^ ERA001
    return a + b

# cpdef function with commented code
cpdef int cpdef_func(int a, int b):
    # y = 3
    # ^ ERA001
    return a * b

# cdef class with commented code in body and methods
cdef class MyClass:
    # z = 4
    # ^ ERA001
    
    def __init__(self, int x):
        self.value = x
    
    cdef void cdef_method(self):
        # a = 5
        # ^ ERA001
        pass
    
    cpdef void cpdef_method(self):
        # b = 6
        # ^ ERA001
        pass
