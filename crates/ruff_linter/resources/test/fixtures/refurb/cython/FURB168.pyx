# FURB168: isinstance-type-none
# Use is None instead of isinstance(obj, type(None))

# Python baseline - should fire
obj = None
x = isinstance(obj, type(None))  # FURB168

# cdef function
cdef void cdef_check():
    value = None
    result = isinstance(value, type(None))  # FURB168

# cpdef function
cpdef bint cpdef_check(object value):
    return isinstance(value, type(None))  # FURB168

# cdef class with methods
cdef class TypeChecker:
    def def_method(self):
        return isinstance(obj, type(None))  # FURB168
    
    cdef bint cdef_method(self, object val):
        return isinstance(val, type(None))  # FURB168
    
    cpdef bint cpdef_method(self, object val):
        return isinstance(val, type(None))  # FURB168

# Negative case - should not fire
if obj is None:
    pass
ok = not (obj is None)
