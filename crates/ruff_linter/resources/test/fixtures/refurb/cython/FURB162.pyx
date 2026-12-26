# FURB162: fromisoformat-replace-z
# Remove unnecessary timezone replacement in datetime.fromisoformat

from datetime import datetime

# Python baseline - should fire
date_str = "2025-01-01T00:00:00Z"
dt = datetime.fromisoformat(date_str.replace("Z", "+00:00"))  # FURB162

# cdef function
cdef void cdef_parse():
    s = "2025-01-01T12:00:00Z"
    result = datetime.fromisoformat(s.replace("Z", "+00:00"))  # FURB162

# cpdef function
cpdef object cpdef_parse(str date_str):
    return datetime.fromisoformat(date_str.replace("Z", "+00:00"))  # FURB162

# cdef class with methods
cdef class DateParser:
    def def_method(self):
        return datetime.fromisoformat("2025-06-15T10:00:00Z".replace("Z", "+00:00"))  # FURB162
    
    cdef object cdef_method(self):
        s = "2020-01-01T00:00:00Z"
        return datetime.fromisoformat(s.replace("Z", "+00:00"))  # FURB162
    
    cpdef object cpdef_method(self):
        return datetime.fromisoformat("2023-12-25T15:30:00Z".replace("Z", "+00:00"))  # FURB162

# Negative case - should not fire
correct = datetime.fromisoformat(date_str)
ok = datetime.fromisoformat("2025-01-01T00:00:00")
