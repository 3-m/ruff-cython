import os
from pathlib import Path

# Baseline: os.chmod in module scope
os.chmod("/foo", 0o755)  # PTH101

# Baseline: os.chmod in def function
def python_func():
    os.chmod("/bar", 0o644)  # PTH101

# Cython: os.chmod in cdef function
cdef void cdef_func():
    os.chmod("/foo", 0o755)  # PTH101

# Cython: os.chmod in cpdef function
cpdef void cpdef_func(str path):
    os.chmod(path, 0o755)  # PTH101

# Cython: os.chmod in cdef class
cdef class FileModifier:
    def modify(self, str path):
        os.chmod(path, 0o755)  # PTH101

# Negative case: using pathlib instead (should NOT trigger PTH101)
Path("/foo").chmod(0o755)
