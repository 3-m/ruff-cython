import pandas as pd

# Python case: .nunique() <= 1 (should fire)
data = pd.Series(range(1000))
if data.nunique() <= 1:  # PD101
    print("Series is constant")

# Python case: .nunique() == 1 (should fire)
if data.nunique() == 1:  # PD101
    print("Series is constant")

# Python case: .nunique() > 1 (should fire)
if data.nunique() > 1:  # PD101
    pass

# Python baseline: good (different comparison)
if data.nunique() == 0:  # silent
    pass

# Cython context
cdef void cdef_func():
    cdef int n
    data = pd.Series(range(100))
    if data.nunique() <= 1:  # PD101
        pass

# Cython cpdef context
cpdef void cpdef_func():
    cdef int n
    data = pd.Series(range(100))
    if data.nunique() == 1:  # PD101
        pass

# Cython class
cdef class MyCythonClass:
    def method(self):
        data = pd.Series(range(100))
        if data.nunique() > 1:  # PD101
            pass
    
    cdef void cdef_method(self):
        data = pd.Series(range(100))
        if data.nunique() == 1:  # PD101
            pass

# Negative case: different comparison
if data.nunique() >= 10:  # silent
    pass
