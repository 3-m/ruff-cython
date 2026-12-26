# FURB189: subclass-builtin

# Python baseline - should fire
class MyStr(str):  # FURB189
    pass

# Negative case - composition instead
class GoodStr:
    def __init__(self, value: str):
        self._value = value

# cdef function with class definition
cdef void cdef_with_class():
    class MyDict(dict):  # FURB189
        pass

# cpdef not-applicable: closures inside cpdef functions not yet supported
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# cdef class with methods
cdef class FileHandler:
    def py_method(self):
        class MyList(list):  # FURB189
            pass
    
    cdef cdef_method(self):
        class CdefDict(dict):  # FURB189
            pass
