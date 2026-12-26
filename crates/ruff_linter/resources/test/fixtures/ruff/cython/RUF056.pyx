d = {"key": "value"}
if d.get("key", False):  # RUF056
    pass

# cdef function
cdef void cdef_dict():
    cdef dict d = {"x": 1}
    if d.get("key", None):  # RUF056
        pass

# cpdef function
cpdef void cpdef_dict():
    d = {}
    if not d.get("key", ""):  # RUF056
        pass

# cdef class
cdef class DictClass:
    def check(self):
        d = {}
        if d.get("key", False):  # RUF056
            pass
