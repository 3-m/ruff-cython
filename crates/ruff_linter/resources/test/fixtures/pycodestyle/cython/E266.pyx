# E266: multiple-leading-hashes-for-block-comment

# Python baseline
## comment
# ^ E266
x = 1
# fine

# cdef function
cdef int cdef_func():
    ## comment
    # ^ E266
    a = 1
    # fine
    return a

# cpdef function
cpdef int cpdef_func():
    ## comment
    # ^ E266
    c = 1
    # fine
    return c

# cdef class
cdef class MyClass:
    cdef int value
    
    def __init__(self):
        ## comment
        # ^ E266
        self.value = 1
        # fine

# Negative case
z = 1
# ok
