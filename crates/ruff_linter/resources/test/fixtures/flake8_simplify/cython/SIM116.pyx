# SIM116: if-else-block-instead-of-dict-lookup
def test_sim116_python(x):
    if x == "a":  # SIM116
        return 1
    elif x == "b":
        return 2
    elif x == "c":
        return 3
    else:
        return 0

# Cython context with C types
cdef int sim116_cdef(str key):
    if key == "a":  # SIM116
        return 1
    elif key == "b":
        return 2
    elif key == "c":
        return 3
    else:
        return 0

# Cython context with cpdef
cpdef str sim116_cpdef(str status):
    if status == "ok":  # SIM116
        return "success"
    elif status == "error":
        return "failure"
    elif status == "pending":
        return "waiting"
    else:
        return "unknown"

# Cython cdef class context
cdef class Mapper:
    def map_value(self, key):
        if key == "a":  # SIM116
            return 1
        elif key == "b":
            return 2
        elif key == "c":
            return 3
        else:
            return 0
