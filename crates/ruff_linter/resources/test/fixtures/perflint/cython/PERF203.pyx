# PERF203 - try-except-in-loop
# Should fire when try-except is inside a loop

# Python baseline
for num in ["1", "2", "three"]:
    try:
        int(num)
    except ValueError:  # PERF203
        pass

# Negative case - good
try:
    for num in ["1", "2", "three"]:
        int(num)
except ValueError:  # silent
    pass

# cdef function
cdef void cdef_try_except():
    cdef int value
    for num in ["1", "2", "three"]:
        try:
            value = int(num)
        except ValueError:  # PERF203
            pass

# cpdef function
cpdef void cpdef_try_except():
    cdef int value
    for num in ["1", "2", "three"]:
        try:
            value = int(num)
        except ValueError:  # PERF203
            pass

# cdef class
cdef class TryExcepter:
    def py_method(self):
        for num in ["1", "2", "three"]:
            try:
                int(num)
            except ValueError:  # PERF203
                pass
    
    cdef void c_method(self):
        cdef int value
        for num in ["1", "2", "three"]:
            try:
                value = int(num)
            except ValueError:  # PERF203
                pass

