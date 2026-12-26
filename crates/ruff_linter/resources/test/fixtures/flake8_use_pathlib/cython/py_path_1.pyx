import py
from pathlib import Path

# py.path.local usage (should fire)
p = py.path.local("../foo")  # PTH124

# In a cdef function
cdef void path_test():
    p = py.path.local("file.txt")  # PTH124

# In a cpdef function
cpdef object path_test_cpdef(str path):
    return py.path.local(path)  # PTH124

# In a cdef class
cdef class FileManager:
    def get_path(self):
        p = py.path.local("data")  # PTH124
        return p

# Negative case: using pathlib instead
result = Path("/etc/config")
