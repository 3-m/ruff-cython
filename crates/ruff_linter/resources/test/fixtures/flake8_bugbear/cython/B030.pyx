# Python case: except with non-exception types (literals)
try:
    pass
except 1:  # B030
    pass

# Cython case: literal in except
def cython_except_literal():
    try:
        pass
    except 2:  # B030
        pass

# OK case: except with real exception
try:
    pass
except ValueError:
    pass

# OK case: Name reference (even if not an exception)
class NotAnException:
    pass

try:
    pass
except NotAnException:  # OK - Name expressions are allowed
    pass

# Cdef function with except
cdef void cdef_except():
    try:
        pass
    except 3:  # B030
        pass

# Cpdef function with except
cpdef void cpdef_except():
    try:
        pass
    except 4:  # B030
        pass

# Cdef class method with except
cdef class ExceptClass:
    def except_method(self):
        try:
            pass
        except 5:  # B030
            pass

# OK case: Cython's legacy `except Type, target:` binds the exception to `target`, which is
# not a second exception type
def cython_except_comma_target(errors):
    try:
        pass
    except ValueError, errors[0]:  # OK
        pass

cdef void cdef_except_comma_target(errors):
    try:
        pass
    except (KeyError, IndexError), errors[0]:  # OK
        pass

cpdef void cpdef_except_comma_target(errors):
    try:
        pass
    except ValueError, (errors[0], errors[1]):  # OK
        pass

cdef class ExceptCommaTargetClass:
    def except_method(self):
        try:
            pass
        except ValueError, self.error:  # OK
            pass
