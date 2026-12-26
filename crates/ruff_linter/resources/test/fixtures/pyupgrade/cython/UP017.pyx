import datetime
from datetime import timezone

# Python baseline: datetime.timezone.utc
now_utc = datetime.datetime.now(datetime.timezone.utc)  # UP017

# Python baseline: imported timezone.utc
dt = datetime.datetime.now(tz=timezone.utc)  # UP017

# Cython: cdef function using timezone.utc
cdef get_utc_cdef():
    return datetime.datetime.now(datetime.timezone.utc)  # UP017

# Cython: cpdef function using timezone.utc
cpdef get_utc_cpdef():
    return datetime.datetime.now(datetime.timezone.utc)  # UP017

# Cython: cdef class using timezone.utc in method
cdef class UtcGetter:
    def get_utc(self):
        return datetime.datetime.now(tz=timezone.utc)  # UP017

# Should not fire: no timezone specified
dt2 = datetime.datetime.now(tz=None)
