# FURB169: type-none-comparison
# Use is None instead of type(x) is type(None)

# Python baseline - should fire
obj = None
if type(obj) is type(None):  # FURB169
    pass

# cdef function
cdef void cdef_check():
    val = None
    if type(val) is type(None):  # FURB169
        pass

# cpdef function
cpdef bint cpdef_check(object val):
    return type(val) is type(None)  # FURB169

# cdef class with methods
cdef class TypeComparator:
    def def_method(self):
        if type(obj) is type(None):  # FURB169
            return True
        return False
    
    cdef bint cdef_method(self, object val):
        return type(val) is type(None)  # FURB169
    
    cpdef bint cpdef_method(self, object val):
        return type(val) is type(None)  # FURB169

# Negative case - should not fire
if obj is None:
    pass
ok = type(obj) is int
