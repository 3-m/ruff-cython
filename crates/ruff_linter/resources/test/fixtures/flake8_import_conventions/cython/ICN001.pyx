# ICN001: unconventional import alias
# Checks for imports that don't use conventional aliases (e.g., pandas should be imported as pd)

# Python baseline: should fire
import matplotlib.pyplot  # ICN001

# Python baseline with proper alias: should NOT fire
import matplotlib.pyplot as plt

# Cython cimports use compile-time namespaces and are not subject to Python
# import alias conventions.
cimport numpy as cnp
cimport numpy as np

# Python imports remain subject to the convention.
import numpy as cnp  # ICN001

# cdef function: should fire for unconventional alias
cdef int check_cdef():
    import altair  # ICN001
    return 1

# cpdef function: should fire for unconventional alias
cpdef int check_cpdef():
    import altair  # ICN001
    return 1

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef int method_cdef(self):
        import numpy  # ICN001
        return 1
    
    # cpdef method: should fire
    cpdef int method_cpdef(self):
        import pandas  # ICN001
        return 1
    
    # def method: should fire
    def method_def(self):
        import matplotlib.pyplot  # ICN001
        return 1

# Negative case: cimport is not affected (C-level)
cimport cython

# Negative case: proper convention
def proper_convention():
    import plotly.express as px
    return px
