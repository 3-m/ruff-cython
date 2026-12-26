# Test T100: debugger calls and imports in Cython

# Python-level debugger call
breakpoint()  # T100

# Python-level imports
import pdb  # T100
from pdb import set_trace  # T100

# Inside a cdef function (should still detect Python debugger calls)
cdef void check_debugger():
    breakpoint()  # T100
    pdb.set_trace()  # T100

# Inside a cpdef function
cpdef void cpdef_debug():
    breakpoint()  # T100

# Inside a cdef class
cdef class DebugClass:
    def method(self):
        breakpoint()  # T100
    
    cpdef void cpdef_method(self):
        breakpoint()  # T100

# C-level declarations with different names should NOT trigger false positives
cdef int debug_value = 5  # No diagnostic - this is a C int
cdef double breakpoint_value = 3.14  # No diagnostic - this is a C double
