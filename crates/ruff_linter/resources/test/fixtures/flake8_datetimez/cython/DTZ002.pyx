# Test DTZ002: call-datetime-today

import datetime

# Python case - should fire
datetime.datetime.today()  # DTZ002

# Cython function context - cdef
cdef void check_time():
    dt = datetime.datetime.today()  # DTZ002

# Cython function context - cpdef
cpdef today_cpdef():
    return datetime.datetime.today()  # DTZ002

# Cython class context
cdef class TimeChecker:
    def check(self):
        return datetime.datetime.today()  # DTZ002
