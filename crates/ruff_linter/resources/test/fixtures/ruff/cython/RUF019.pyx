# RUF019: unnecessary-key-check

# Python context: should trigger
d = {}
if "k" in d and d["k"]:  # RUF019
    pass

# Cython context: Python dicts
def python_dict_check():
    data = {"key": "value"}
    if "key" in data and data["key"]:  # RUF019
        return True
    return False

# cdef function
cdef void cdef_key_check():
    cdef dict data = {"key": "value"}
    # Should trigger: redundant key check
    if "key" in data and data["key"]:  # RUF019
        pass

# cpdef function
cpdef bint cpdef_key_check(dict data):
    # Should trigger: redundant key check
    if "key" in data and data["key"]:  # RUF019
        return True
    return False

# Cython context: cdef class
cdef class MyClass:
    cdef dict data
    def check_key(self):
        # This should still trigger for Python-level dict operations
        if "key" in self.data and self.data["key"]:  # RUF019
            return True
        return False

# No diagnostic: assignment
v = "k" in d and d["k"]  # OK

# No diagnostic: function call in condition
def f():
    return "k"

if f() in d and d[f()]:  # OK (calling f twice is different)
    pass
