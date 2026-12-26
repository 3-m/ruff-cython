# NPY002 - numpy-legacy-random
# Should fire on legacy np.random calls in Python
# Should also fire in Cython code

import numpy as np

# Python baseline case: legacy np.random call (should fire)
def python_legacy_random():
    np.random.seed(1337)  # NPY002
    np.random.normal()  # NPY002

# Cdef function: legacy np.random call (should fire)
cdef void cdef_legacy_random():
    np.random.seed(1337)  # NPY002
    np.random.normal()  # NPY002

# Cpdef function: legacy np.random call (should fire)
cpdef void cpdef_legacy_random():
    np.random.seed(42)  # NPY002
    np.random.poisson(3.0)  # NPY002

# Cdef class with methods
cdef class LegacyRandomClass:
    cdef void cdef_method(self):
        np.random.normal(0, 1)  # NPY002

    def def_method(self):
        np.random.uniform()  # NPY002

    cpdef void cpdef_method(self):
        np.random.randint(10)  # NPY002

# Negative case: using new Generator API (should not fire)
def new_generator():
    rng = np.random.default_rng(1337)
    return rng.normal()

def new_generator2():
    rng = np.random.default_rng(42)
    return rng.normal()

# Negative case: accessing numpy module differently (should not fire)
cdef void cdef_not_legacy():
    x = np.array([1, 2, 3])
    return
