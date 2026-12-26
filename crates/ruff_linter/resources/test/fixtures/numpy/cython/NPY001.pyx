# Python-style usage (should fire)
import numpy as np

# Direct usage
result = np.int  # NPY001
x = np.float  # NPY001
y = np.object  # NPY001

# Cython context: inside a cdef function with C-typed locals (should still fire)
cdef void cython_func():
    cdef long c_val = 42
    t = np.int  # NPY001
    
# Cython context: inside a cpdef function
cpdef void cpdef_func():
    x = np.float  # NPY001

# Cython context: inside a cdef class method (should still fire)
cdef class MyClass:
    def get_type(self):
        return np.object  # NPY001
