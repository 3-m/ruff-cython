import datetime

# Python case - should fire
datetime.datetime.min  # DTZ901

datetime.datetime.max  # DTZ901

datetime.date.min

# Cython case - in cpdef
cpdef get_min():
    return datetime.datetime.min  # DTZ901

# Cython case - in cdef
cdef get_max_cdef():
    return datetime.datetime.max  # DTZ901

# Cython case - in cdef class
cdef class DateExtremes:
    def min_date(self):
        return datetime.date.min
    
    cpdef get_extremes(self):
        return datetime.datetime.min  # DTZ901
