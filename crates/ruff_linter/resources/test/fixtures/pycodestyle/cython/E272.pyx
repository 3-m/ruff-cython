# E272: multiple-spaces-before-keyword

# Python baseline
x = 1  and 2  # E272
y = 1 and 2

# cdef function
cdef int cdef_func():
    a = 1  and 2  # E272
    b = 1 and 2
    return a

# cpdef function
cpdef int cpdef_func():
    c = 1  and 2  # E272
    d = 1 and 2
    return c

# cdef class
cdef class MyClass:
    cdef int value
    
    def __init__(self):
        self.value = 1  and 2  # E272
        self.x = 1 and 2

# Negative case
z = 1 and 2
