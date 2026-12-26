# FURB154: repeated-global

# Python baseline
def python_function():
    global first  # FURB154
    global second
    first = second = 1

# cdef function
cdef void c_function():
    global first  # FURB154
    global second
    first = second = 3

# cpdef function
cpdef int cython_function():
    global first  # FURB154
    global second
    first = second = 2
    return first

# cdef class
cdef class GlobalTest:
    def method(self):
        global first  # FURB154
        global second
        first = second = 4

