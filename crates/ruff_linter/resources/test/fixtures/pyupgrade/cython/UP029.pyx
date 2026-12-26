# UP029: unnecessary_builtin_import
# from builtins import ... is unnecessary in Python 3

# Python baseline: should fire
from builtins import str  # UP029

# Python baseline: should NOT fire
import builtins

# cdef function: should fire
cdef void check_cdef():
    from builtins import list  # UP029

# cpdef function: should fire
cpdef void check_cpdef():
    from builtins import dict  # UP029

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        from builtins import int  # UP029
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        from builtins import str  # UP029
    
    # def method: should fire
    def method_def(self):
        from builtins import list  # UP029

# Negative case: plain import
def negative_case():
    import builtins
    return builtins
