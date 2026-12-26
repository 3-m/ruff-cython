# Python-style usage (should fire)
import numpy as np

# Deprecated functions
result1 = np.round_(np.array([1.2, 3.4]))  # NPY003
result2 = np.product(np.array([1, 2, 3]))  # NPY003
result3 = np.cumproduct(np.array([1, 2, 3]))  # NPY003
result4 = np.sometrue(np.array([True, False]))  # NPY003
result5 = np.alltrue(np.array([True, True]))  # NPY003

# Cython context: inside a cdef function (should still fire)
cdef void test_deprecated():
    result = np.round_(np.array([1.0, 2.0]))  # NPY003

# Cython context: inside a cpdef function
cpdef void test_deprecated_cpdef():
    result = np.product(np.array([1, 2, 3]))  # NPY003

# Cython context: inside a cdef class (should still fire)
cdef class MyClass:
    def use_deprecated(self):
        return np.cumproduct(np.array([1, 2, 3]))  # NPY003
