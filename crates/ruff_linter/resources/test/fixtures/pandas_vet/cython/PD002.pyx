# PD002: Use of inplace=True in pandas
import pandas as pd

# Python baseline: bad
x = pd.DataFrame()
x.drop(["a"], axis=1, inplace=True)  # PD002
x.sort_values("name", inplace=True)  # PD002

# Python baseline: good (inplace=False)
x.drop(["a"], axis=1, inplace=False)  # silent

# cdef function: should fire
cdef void process_dataframe_cdef(object df):
    df.drop(["a"], axis=1, inplace=True)  # PD002
    df.sort_values("name", inplace=True)  # PD002

# cdef function safe variant (should not fire)
cdef void process_safe_cdef(object df):
    df.drop(["a"], axis=1, inplace=False)  # silent

# cpdef function: should fire
cpdef void process_dataframe(object df):
    df.drop(["a"], axis=1, inplace=True)  # PD002
    df.sort_values("name", inplace=True)  # PD002

# cpdef safe variant (should not fire)
cpdef void process_safe(object df):
    df.drop(["a"], axis=1, inplace=False)  # silent

# cdef class: should fire in methods
cdef class DataFrameProcessor:
    def process(self, object df):
        df.drop(["a"], axis=1, inplace=True)  # PD002
        df.sort_values("name", inplace=True)  # PD002
    
    def process_safe(self, object df):
        df.drop(["a"], axis=1, inplace=False)  # silent
