# E101: mixed-spaces-and-tabs

# Python baseline
x = (
	  1,  # E101
)

# cdef function
cdef int cdef_func():
    x = (
	  1,  # E101
    )
    return 0

# cpdef function
cpdef int cpdef_func():
    x = (
	  1,  # E101
    )
    return 0

# cdef class
cdef class MyClass:
    x = (
	  1,  # E101
    )
    def method(self):
        y = (
	  1,  # E101
        )
        return 0

# Negative case
y = (
    2,
)