import pandas as pd

# Positive case: pd.read_table with sep="," should fire
df = pd.read_table("data.csv", sep=",")  # PD012

# Negative case: pd.read_table with default sep
df2 = pd.read_table("data.tsv")  # silent

# Negative case: pd.read_csv
df3 = pd.read_csv("data.csv")  # silent

# Cython context: inside a cdef function
cdef void load_data():
    df = pd.read_table("data.csv", sep=",")  # PD012

# Cython context: inside a cpdef function
cpdef object load_data_cpdef():
    df = pd.read_table("data.csv", sep=",")  # PD012
    return df

# Cython context: inside a cdef class
cdef class DataLoader:
    def load(self):
        df = pd.read_table("data.csv", sep=",")  # PD012
        return df
    
    cdef object load_cdef(self):
        df = pd.read_table("data.csv", sep=",")  # PD012
        return df
