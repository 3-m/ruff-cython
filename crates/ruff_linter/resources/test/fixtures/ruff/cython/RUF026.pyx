from collections import defaultdict

# Python case - should fire
def python_func():
    defaultdict(default_factory=int)  # RUF026
    defaultdict(default_factory=list)  # RUF026
    defaultdict(default_factory=dict)  # RUF026

# Cython cdef function - should fire
cdef void cdef_func():
    defaultdict(default_factory=int)  # RUF026
    defaultdict(default_factory=list)  # RUF026

# Cython cpdef function - should fire
cpdef void cpdef_func():
    defaultdict(default_factory=int)  # RUF026
    defaultdict(default_factory=list)  # RUF026

# Cython class method - should fire
cdef class CythonClass:
    def method(self):
        defaultdict(default_factory=list)  # RUF026
        defaultdict(default_factory=tuple)  # RUF026
    
    cpdef void cdef_method(self):
        defaultdict(default_factory=int)  # RUF026

# Okay - should not fire
def ok_func():
    defaultdict(int)
    defaultdict(list)
    defaultdict()
    defaultdict(default_factory=1)  # OK - non-callable
