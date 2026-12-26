import pandas as pd

# Python baseline: def with pd.merge - should fire
def py_func_merge():
    df1 = pd.read_csv("a.csv")
    df2 = pd.read_csv("b.csv")
    return pd.merge(df1, df2)  # PD015

# cdef function with pd.merge - check if fires
cdef cdef_func_merge():
    cdef object df1 = pd.read_csv("a.csv")
    cdef object df2 = pd.read_csv("b.csv")
    return pd.merge(df1, df2)  # PD015

# cpdef function with pd.merge - check if fires
cpdef cpdef_func_merge():
    cdef object df1 = pd.read_csv("a.csv")
    cdef object df2 = pd.read_csv("b.csv")
    return pd.merge(df1, df2)  # PD015

# cdef class with methods using pd.merge
cdef class DataFrameMerger:
    def merge_in_def(self):
        cdef object df1 = pd.read_csv("a.csv")
        cdef object df2 = pd.read_csv("b.csv")
        return pd.merge(df1, df2)  # PD015

    cdef merge_in_cdef(self):
        cdef object df1 = pd.read_csv("a.csv")
        cdef object df2 = pd.read_csv("b.csv")
        return pd.merge(df1, df2)  # PD015

    cpdef merge_in_cpdef(self):
        cdef object df1 = pd.read_csv("a.csv")
        cdef object df2 = pd.read_csv("b.csv")
        return pd.merge(df1, df2)  # PD015

# Negative case: using .merge method instead - should NOT fire
df_method = pd.read_csv("a.csv").merge(pd.read_csv("b.csv"))
