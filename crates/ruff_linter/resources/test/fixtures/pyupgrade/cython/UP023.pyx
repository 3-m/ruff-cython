# UP023: deprecated_c_element_tree
# cElementTree is deprecated, use ElementTree

# Python baseline: should fire
from xml.etree import cElementTree as ET  # UP023

# Python baseline: should NOT fire
from xml.etree import ElementTree

# cdef function: should fire
cdef void check_cdef():
    from xml.etree import cElementTree as ET  # UP023

# cpdef function: should fire
cpdef void check_cpdef():
    from xml.etree import cElementTree as ET  # UP023

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        from xml.etree import cElementTree as ET  # UP023
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        from xml.etree import cElementTree as ET  # UP023
    
    # def method: should fire
    def method_def(self):
        from xml.etree import cElementTree as ET  # UP023

# Negative case: correct import
def negative_case():
    from xml.etree import ElementTree
    return ElementTree
