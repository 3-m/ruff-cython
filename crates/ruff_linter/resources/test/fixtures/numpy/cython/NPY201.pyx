# Python-style usage (should fire)
import numpy as np

# NumPy 2.0 deprecations
x1 = np.add_docstring  # NPY201
x2 = np.disp(10)  # NPY201
x3 = np.fastCopyAndTranspose([1, 2, 3])  # NPY201
x4 = np.Inf  # NPY201
x5 = np.NaN  # NPY201
x6 = np.NINF  # NPY201
x7 = np.NZERO  # NPY201

# Cython context: inside cdef function (should still fire)
cdef void test_numpy_2_0():
    x = np.disp(10)  # NPY201
    y = np.fastCopyAndTranspose([1, 2, 3])  # NPY201

# Cython context: inside cpdef function
cpdef void test_numpy_2_0_cpdef():
    x = np.Inf  # NPY201

# Cython context: inside cdef class (should still fire)
cdef class MyClass:
    def get_constant(self):
        return np.NaN  # NPY201
