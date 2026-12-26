import datetime

# Python case - should fire
datetime.date.today()  # DTZ011

# Cython case - cpdef function
cpdef today_cpdef():
    return datetime.date.today()  # DTZ011

# Cython case - cdef function
cdef today_cdef():
    return datetime.date.today()  # DTZ011

# Cython case - in cdef class
cdef class DateProvider:
    def get_today(self):
        return datetime.date.today()  # DTZ011
