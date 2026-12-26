import datetime

# Python case - should fire
datetime.datetime(2000, 1, 1, 0, 0, 0)  # DTZ001

# Cython case - cpdef function calling datetime
cpdef make_datetime():
    return datetime.datetime(2000, 1, 1, 0, 0, 0)  # DTZ001

# Cython case - cdef function
cdef make_datetime_cdef():
    return datetime.datetime(2000, 1, 1, 0, 0, 0)  # DTZ001

# Cython case - in cdef class
cdef class DateContainer:
    def get_date(self):
        return datetime.datetime(2000, 1, 1, 0, 0, 0)  # DTZ001
