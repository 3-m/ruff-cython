# Test PLR0402: Manual from import

# Python baseline (module scope - should fire)
import concurrent.futures as futures  # PLR0402

# Cython baseline (module scope - should fire)
import os.path as path  # PLR0402

# Using the imported names
x = futures.ThreadPoolExecutor
y = path.join

# Correct imports (should not fire)
from concurrent import futures as f2
from os import path as p2

# Different alias names (should not fire) - not the module name
import concurrent.futures as pool
import os.path as filepath

# cdef function with import - rule applies to imports in any scope
cdef void cdef_func():
    import collections.abc as abc  # PLR0402
    pass

# cpdef function with import - rule applies to imports in any scope
cpdef void cpdef_func():
    import email.mime as mime  # PLR0402
    pass

# cdef class with methods containing imports - rule applies to imports in any scope
cdef class CythonClass:
    def python_method(self):
        import urllib.parse as parse  # PLR0402
        pass
    
    cdef void cdef_method(self):
        import xml.etree as etree  # PLR0402
        pass
    
    cpdef void cpdef_method(self):
        import json.tool as tool  # PLR0402
        pass
