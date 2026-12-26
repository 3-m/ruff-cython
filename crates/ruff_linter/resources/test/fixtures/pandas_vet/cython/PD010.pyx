import pandas as pd

# Python case: .pivot call (should fire)
df = pd.read_csv("cities.csv")
df.pivot(index="city", columns="year", values="population")  # PD010

# Python case: .unstack call (should fire)
df.unstack()  # PD010

# Python baseline: good
df.pivot_table()  # silent

# Cython context
cdef void cdef_func():
    cdef int n
    df = pd.read_csv("cities.csv")
    df.pivot(index="city")  # PD010

# Cython context: cpdef
cpdef void cdef_func_cpdef():
    cdef int n
    df = pd.read_csv("cities.csv")
    df.pivot(index="city")  # PD010

# Cython class
cdef class MyCythonClass:
    def method(self):
        df = pd.read_csv("cities.csv")
        df.unstack()  # PD010
    
    cdef void cdef_method(self):
        df = pd.read_csv("cities.csv")
        df.pivot(index="city")  # PD010

# Negative case
df.pivot_table()  # silent
