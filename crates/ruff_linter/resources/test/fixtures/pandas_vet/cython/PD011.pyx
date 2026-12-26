import pandas as pd

# Python case: .values access (should fire)
animals = pd.read_csv("animals.csv").values  # PD011

# Python baseline: good alternatives
animals = pd.read_csv("animals.csv").to_numpy()  # silent
animals = pd.read_csv("animals.csv").array  # silent

# Cython context
cdef void cdef_func():
    cdef int n
    animals = pd.read_csv("animals.csv").values  # PD011

# Cython context: cpdef
cpdef void cdef_func_cpdef():
    cdef int n
    animals = pd.read_csv("animals.csv").values  # PD011

# Cython class
cdef class MyCythonClass:
    def method(self):
        animals = pd.read_csv("animals.csv").values  # PD011
    
    cdef void cdef_method(self):
        animals = pd.read_csv("animals.csv").values  # PD011

# Negative cases
animals = pd.read_csv("animals.csv").to_numpy()  # silent
animals = pd.read_csv("animals.csv").array  # silent
