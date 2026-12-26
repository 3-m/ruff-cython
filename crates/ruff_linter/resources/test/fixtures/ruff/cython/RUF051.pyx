dictionary = {"key": "value"}
if "key" in dictionary:
    del dictionary["key"]  # RUF051

# cdef function
cdef void cdef_del():
    cdef dict d = {"a": 1}
    if "a" in d:
        del d["a"]  # RUF051

# cpdef function
cpdef void cpdef_del():
    d = {"x": 1}
    if "x" in d:
        del d["x"]  # RUF051

# cdef class
cdef class DelClass:
    def process(self):
        d = {"key": 1}
        if "key" in d:
            del d["key"]  # RUF051
