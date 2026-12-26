# E271: multiple-spaces-after-keyword

# Python baseline
x = True and  False  # E271
y = True and False

# cdef function
cdef int cdef_func():
    a = True and  False  # E271
    b = True and False
    return a

# cpdef function
cpdef int cpdef_func():
    c = True and  False  # E271
    d = True and False
    return c

# cdef class
cdef class MyClass:
    cdef int value
    
    def __init__(self):
        self.value = True and  False  # E271
        self.x = True and False

# Negative case
z = True and False
