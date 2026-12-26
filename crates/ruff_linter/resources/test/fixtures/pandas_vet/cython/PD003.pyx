import pandas as pd

# pandas .isnull() usage (should fire - prefer .isna())
df = pd.DataFrame()
result = df.isnull()  # PD003

# Python baseline: good
result = df.isna()  # silent

# In a cdef function
cdef void pandas_test():
    df = pd.DataFrame()
    mask = df.isnull()  # PD003

# In a cpdef function
cpdef void pandas_test_cpdef():
    df = pd.DataFrame()
    mask = df.isnull()  # PD003

# In a cdef class
cdef class DataFrameChecker:
    def check_nulls(self):
        df = pd.DataFrame()
        null_mask = df.isnull()  # PD003
        return null_mask
    
    cdef void cdef_method(self):
        df = pd.DataFrame()
        mask = df.isnull()  # PD003

# With variables
series = pd.Series([1, None, 3])
is_null = series.isnull()  # PD003

# Pandas function-level usage
pd.isnull(df)  # PD003
