# Using global statement
x = 1

def func():
    global x  # PLW0603
    x = 2

# Cython cdef
cdef global_in_cdef():
    global x  # PLW0603
    x = 3

# Cython cpdef
cpdef global_in_cpdef():
    global x  # PLW0603
    x = 4

# Cython cdef class
cdef class GlobalUser:
    def use_global(self):
        global x  # PLW0603
        x = 5

# Negative: no global statement
y = 1
