# Test DTZ004: call-datetime-utcfromtimestamp

import datetime

# Python case - should fire
datetime.datetime.utcfromtimestamp(1000)  # DTZ004

# Cython function context - cdef
cdef void check_time():
    dt = datetime.datetime.utcfromtimestamp(2000)  # DTZ004

# Cython function context - cpdef
cpdef utcfromtimestamp_cpdef():
    return datetime.datetime.utcfromtimestamp(3000)  # DTZ004

# Cython class context
cdef class TimeChecker:
    def check(self):
        return datetime.datetime.utcfromtimestamp(4000)  # DTZ004
