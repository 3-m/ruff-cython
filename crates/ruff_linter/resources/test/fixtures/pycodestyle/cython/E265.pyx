# E265: no-space-after-block-comment

# Python baseline
#E265
x = 1
# fine

# cdef function
cdef int cdef_func():
    #E265
    a = 1
    # fine
    return a

# cpdef function
cpdef int cpdef_func():
    #E265
    c = 1
    # fine
    return c

# cdef class
cdef class MyClass:
    cdef int value
    
    def __init__(self):
        #E265
        self.value = 1
        # fine

# Negative case
z = 1
# ok
