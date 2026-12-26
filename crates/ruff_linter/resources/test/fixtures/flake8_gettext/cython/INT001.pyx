# INT001: f-string in gettext function call
import gettext

# Python def baseline cases
name = "world"
gettext.gettext(f"Hello {name}")  # INT001
gettext.ngettext(f"One {name}", f"Many {name}", 1)  # INT001

# cdef function with f-string
cdef void check_cdef_fstring(str name):
    gettext.gettext(f"Hello {name}")  # INT001
    gettext.ngettext(f"One {name}", f"Many {name}", 1)  # INT001

# cpdef function with f-string
cpdef check_cpdef_fstring(str name):
    gettext.gettext(f"Hello {name}")  # INT001
    gettext.ngettext(f"One {name}", f"Many {name}", 1)  # INT001

# cdef class method with f-string
cdef class TestClass:
    def test_method(self, str name):
        gettext.gettext(f"Hello {name}")  # INT001
        gettext.ngettext(f"One {name}", f"Many {name}", 1)  # INT001

# Baseline Python case: regular string (no violation)
gettext.gettext("Hello world")

# Negative case: string variable (not an f-string)
msg = "Hello world"
gettext.gettext(msg)
