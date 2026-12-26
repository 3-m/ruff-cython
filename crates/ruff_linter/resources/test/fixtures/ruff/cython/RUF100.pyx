# Python baseline
value = 1  # noqa: F401
# ^ RUF100

# In cdef function
cdef void cdef_func():
    x = 2  # noqa: F401
# ^ RUF100

# In cpdef function
cpdef void cpdef_func():
    y = 3  # noqa: F401
# ^ RUF100

# In cdef class
cdef class MyClass:
    cdef int z
    
    def method(self):
        w = 4  # noqa: F401
# ^ RUF100
