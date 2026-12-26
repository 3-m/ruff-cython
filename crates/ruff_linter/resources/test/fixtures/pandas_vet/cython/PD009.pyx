import pandas as pd

# Python case: .iat access (should fire)
students_df = pd.read_csv("students.csv")
students_df.iat[0]  # PD009

# Python baseline: good
students_df.iloc[0]  # silent

# Cython context
cdef void cdef_func():
    cdef int n
    students_df = pd.read_csv("students.csv")
    students_df.iat[0]  # PD009

# Cython context: cpdef
cpdef void cdef_func_cpdef():
    cdef int n
    students_df = pd.read_csv("students.csv")
    students_df.iat[0]  # PD009

# Cython class
cdef class MyCythonClass:
    cdef int value
    
    def method(self):
        students_df = pd.read_csv("students.csv")
        students_df.iat[0]  # PD009
    
    cdef void cdef_method(self):
        students_df = pd.read_csv("students.csv")
        students_df.iat[0]  # PD009

# Negative case
students_df.iloc[0]  # silent
