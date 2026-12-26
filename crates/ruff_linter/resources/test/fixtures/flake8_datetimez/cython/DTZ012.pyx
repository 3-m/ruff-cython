import datetime

# Python case - should fire
datetime.date.fromtimestamp(0)  # DTZ012

# Cython case - cpdef function
cpdef date_from_ts():
    return datetime.date.fromtimestamp(0)  # DTZ012

# Cython case - cdef function
cdef date_from_ts_cdef():
    return datetime.date.fromtimestamp(0)  # DTZ012

# Cython case - in cdef class
cdef class DateFactory:
    def from_ts(self):
        return datetime.date.fromtimestamp(0)  # DTZ012
