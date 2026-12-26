import datetime

# Python case - should fire
datetime.datetime.strptime("2000-01-01", "%Y-%m-%d")  # DTZ007

# Cython case - cpdef function
cpdef strptime_cpdef():
    return datetime.datetime.strptime("2000-01-01", "%Y-%m-%d")  # DTZ007

# Cython case - cdef function
cdef strptime_cdef():
    return datetime.datetime.strptime("2000-01-01", "%Y-%m-%d")  # DTZ007

# Cython case - in cdef class
cdef class DateParser:
    def parse(self):
        return datetime.datetime.strptime("2000-01-01", "%Y-%m-%d")  # DTZ007
