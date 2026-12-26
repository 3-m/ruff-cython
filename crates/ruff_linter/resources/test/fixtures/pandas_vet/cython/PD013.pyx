import pandas as pd

# Python case: .stack call (should fire)
cities_df = pd.read_csv("cities.csv")
cities_df.set_index("city").stack()  # PD013

# Python baseline: good
cities_df.melt()  # silent

# Cython context
cdef void cdef_func():
    cdef int n
    cities_df = pd.read_csv("cities.csv")
    cities_df.stack()  # PD013

# Cython context: cpdef
cpdef void cdef_func_cpdef():
    cdef int n
    cities_df = pd.read_csv("cities.csv")
    cities_df.stack()  # PD013

# Cython class
cdef class MyCythonClass:
    def method(self):
        cities_df = pd.read_csv("cities.csv")
        cities_df.stack()  # PD013
    
    cdef void cdef_method(self):
        cities_df = pd.read_csv("cities.csv")
        cities_df.stack()  # PD013

# Negative case
cities_df.melt()  # silent
