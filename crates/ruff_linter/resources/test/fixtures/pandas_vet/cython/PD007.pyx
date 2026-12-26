import pandas as pd

# Python case: .ix access (should fire)
students_df = pd.read_csv("students.csv")
students_df.ix[0]  # PD007

# Python baseline: good
students_df.iloc[0]  # silent

# Cython context: .ix inside cdef function with C-typed locals
cdef void cdef_func():
    cdef int n
    students_df = pd.read_csv("students.csv")
    students_df.ix[0]  # PD007

# Cython context: .ix inside cpdef function
cpdef void cdef_func_cpdef():
    cdef int n
    students_df = pd.read_csv("students.csv")
    students_df.ix[0]  # PD007

# Cython class context
cdef class MyCythonClass:
    cdef int value
    
    def method(self):
        students_df = pd.read_csv("students.csv")
        students_df.ix[0]  # PD007
    
    cdef void cdef_method(self):
        students_df = pd.read_csv("students.csv")
        students_df.ix[0]  # PD007

# Negative case: similar but different attribute (should not fire)
students_df.iloc[0]  # silent
