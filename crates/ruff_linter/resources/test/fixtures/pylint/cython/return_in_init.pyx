# not-applicable(cdef): cython error "Return with value in void function"
# not-applicable(cpdef): cython error "Extension types cannot be declared cpdef"
# not-applicable(cdef class): cython error "Return with value in void function"

# PLE0101: return-in-init

# Positive example from docs (should fire)
class Example:
    def __init__(self):
        return []  # PLE0101

# Cython: regular function returning value (not in __init__)
def regular_function():
    return 1

# Cython: no fire - return None
class ReturnNone:
    def __init__(self):
        return None

# Cython: no fire - implicit return
class ImplicitReturn:
    def __init__(self):
        self.x = 1

# Cython: no fire - return in other method
class OtherReturn:
    def other_method(self):
        return 1
