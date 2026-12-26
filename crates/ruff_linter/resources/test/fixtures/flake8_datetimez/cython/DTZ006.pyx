import datetime

# Python case - should fire
datetime.datetime.fromtimestamp(0)  # DTZ006

# Cython case - cpdef function
cpdef fromtimestamp_cpdef():
    return datetime.datetime.fromtimestamp(0)  # DTZ006

# Cython case - cdef function
cdef fromtimestamp_cdef():
    return datetime.datetime.fromtimestamp(0)  # DTZ006

# Cython case - in cdef class
cdef class DateContainer:
    def from_ts(self):
        return datetime.datetime.fromtimestamp(0)  # DTZ006
