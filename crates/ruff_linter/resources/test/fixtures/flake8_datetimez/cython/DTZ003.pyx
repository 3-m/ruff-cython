# Test DTZ003: call-datetime-utcnow

import datetime

# Python case - should fire
datetime.datetime.utcnow()  # DTZ003

# Cython function context - cdef
cdef void check_time():
    dt = datetime.datetime.utcnow()  # DTZ003

# Cython function context - cpdef
cpdef utcnow_cpdef():
    return datetime.datetime.utcnow()  # DTZ003

# Cython class context
cdef class TimeChecker:
    def check(self):
        return datetime.datetime.utcnow()  # DTZ003
