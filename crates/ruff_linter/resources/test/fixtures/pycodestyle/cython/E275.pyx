# E275: missing-whitespace-after-keyword

# Python baseline
if(True):  # E275
    pass
if True:
    pass

# cdef function
cdef int cdef_func():
    if(True):  # E275
        pass
    if True:
        pass
    return 1

# cpdef function
cpdef int cpdef_func():
    if(True):  # E275
        pass
    if True:
        pass
    return 1

# cdef class
cdef class MyClass:
    cdef int value
    
    def __init__(self):
        if(True):  # E275
            pass
        if True:
            pass

# Negative case
z = 1
