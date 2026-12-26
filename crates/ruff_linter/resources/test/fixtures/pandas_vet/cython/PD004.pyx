import pandas as pd

# pandas .notnull() usage (should fire - prefer .notna())
df = pd.DataFrame()
result = df.notnull()  # PD004

# Python baseline: good
result = df.notna()  # silent

# In a cdef function
cdef void pandas_notna_test():
    df = pd.DataFrame()
    mask = df.notnull()  # PD004

# In a cpdef function
cpdef void pandas_notna_test_cpdef():
    df = pd.DataFrame()
    mask = df.notnull()  # PD004

# In a cdef class
cdef class DataFrameProcessor:
    def check_not_null(self):
        df = pd.DataFrame()
        not_null_mask = df.notnull()  # PD004
        return not_null_mask
    
    cdef void cdef_method(self):
        df = pd.DataFrame()
        mask = df.notnull()  # PD004

# With variables
series = pd.Series([1, None, 3])
is_not_null = series.notnull()  # PD004

# Pandas function-level usage
pd.notnull(df)  # PD004
