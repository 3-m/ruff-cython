import os
from pathlib import Path

# Baseline: os.path.abspath in module scope
abspath_result = os.path.abspath("/foo")  # PTH100

# Baseline: os.path.abspath in def function
def python_func():
    path = os.path.abspath(".")  # PTH100
    return path

# Cython: os.path.abspath in cdef function
cdef void cdef_func():
    path = os.path.abspath(".")  # PTH100

# Cython: os.path.abspath in cpdef function
cpdef object cpdef_func(str path):
    return os.path.abspath(path)  # PTH100

# Cython: os.path.abspath in cdef class
cdef class PathResolver:
    def resolve(self, str path):
        return os.path.abspath(path)  # PTH100

# Negative case: using pathlib instead (should NOT trigger PTH100)
resolved = Path("/foo").resolve()
