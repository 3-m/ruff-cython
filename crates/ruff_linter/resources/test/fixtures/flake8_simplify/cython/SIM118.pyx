# SIM118: in-dict-keys

# Python case - should trigger
def test1():
    foo = {}
    key = "x"
    if key in foo.keys():  # SIM118
        pass

# Python case - correct usage - should not trigger
def test2():
    foo = {}
    key = "x"
    if key in foo:
        pass

# Cython function - should trigger
def check_dict():
    d = {}
    if "x" in d.keys():  # SIM118
        pass

# Cython `dict` parameters accept None unless explicitly marked `not None`, so
# this fix must remain unsafe.
def check_nullable_dict(dict d):
    if "x" in d.keys():  # SIM118
        pass

def check_non_nullable_dict(dict d not None):
    if "x" in d.keys():  # SIM118
        pass

# Cython cdef function - should trigger
cdef check_dict_cdef():
    cdef dict d = {}
    if "x" in d.keys():  # SIM118
        pass

# Cython cpdef function - should trigger
cpdef check_dict_cpdef():
    cdef dict d = {}
    if "x" in d.keys():  # SIM118
        pass

# Cython cdef class - should trigger
cdef class DictChecker:
    def check(self):
        d = {}
        if "x" in d.keys():  # SIM118
            pass
    
    cdef check_cdef(self):
        cdef dict d = {}
        if "x" in d.keys():  # SIM118
            pass

# Edge case: self.keys() should not trigger
class MyDict:
    def __contains__(self, key):
        return key in self.keys()
