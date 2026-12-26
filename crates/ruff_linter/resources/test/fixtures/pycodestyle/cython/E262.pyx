# E262: no-space-after-inline-comment

# Python baseline
x = 1  #E262
y = 1  # fine

# cdef function
cdef int cdef_func():
    a = 1  #E262
    b = 1  # fine
    return a

# cpdef function
cpdef int cpdef_func():
    c = 1  #E262
    d = 1  # fine
    return c

# cdef class
cdef class MyClass:
    cdef int value
    
    def __init__(self):
        self.value = 1  #E262
        self.value = 1  # fine

# Negative case
z = 1  # ok
