# PLE1507: invalid-envvar-value

import os

# Should fire: invalid type for getenv key
os.getenv(1)  # PLE1507
os.getenv(x=1)

# Should not fire: string key
os.getenv("KEY")
os.getenv(key="KEY")

# Cython: cdef function
cdef void get_env_cdef():
    os.getenv(1)  # PLE1507
    cdef int key = 1
    os.getenv(key)

# Cython: cpdef function
cpdef get_env_cpdef(int x):
    os.getenv(1)  # PLE1507
    os.getenv(x)
    os.getenv("PATH")  # should not fire
    return "OK"

# Cython: cdef class
cdef class EnvChecker:
    cdef int key_var
    
    def check_method(self):
        os.getenv(1)  # PLE1507
        os.getenv("KEY")  # should not fire
        
    cpdef check_cpdef(self, int x):
        os.getenv(x)
        os.getenv("PATH")  # should not fire
