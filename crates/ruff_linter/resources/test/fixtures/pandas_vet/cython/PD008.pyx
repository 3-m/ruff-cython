import pandas as pd

# Python case: .at access (should fire)
students_df = pd.read_csv("students.csv")
students_df.at["Maria"]  # PD008

# Python baseline: good
students_df.loc["Maria"]  # silent

# Cython context
cdef void cdef_func():
    cdef int n
    students_df = pd.read_csv("students.csv")
    students_df.at["Maria"]  # PD008

# Cython context: cpdef
cpdef void cdef_func_cpdef():
    cdef int n
    students_df = pd.read_csv("students.csv")
    students_df.at["Maria"]  # PD008

# Cython class
cdef class MyCythonClass:
    cdef int value
    
    def method(self):
        students_df = pd.read_csv("students.csv")
        students_df.at["Maria"]  # PD008
    
    cdef void cdef_method(self):
        students_df = pd.read_csv("students.csv")
        students_df.at["Maria"]  # PD008

# Negative case
students_df.loc["Maria"]  # silent
