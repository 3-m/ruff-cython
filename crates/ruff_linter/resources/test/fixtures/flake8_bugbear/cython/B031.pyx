import itertools
from itertools import groupby

shoppers = ["Jane", "Joe", "Sarah"]

# Python case: groupby generator reused
for _section, section_items in groupby(shoppers, key=lambda p: p[0]):
    for shopper in shoppers:
        print(shopper, section_items)  # B031
    # We're outside the nested loop and used the group again.
    print(shopper, section_items)  # B031

# Cython case: groupby in def function
def cython_groupby():
    for _section, section_items in groupby(shoppers, key=lambda p: p[0]):
        for shopper in shoppers:
            print(shopper, section_items)  # B031
        print(shopper, section_items)  # B031

# OK case: only used inside the loop
for _section, section_items in groupby(shoppers, key=lambda p: p[0]):
    print(section_items)

# Cdef function with groupby
cdef void cdef_groupby():
    for _section, section_items in groupby(shoppers, key=lambda p: p[0]):
        for shopper in shoppers:
            print(shopper, section_items)  # B031
        print(shopper, section_items)  # B031

# cpdef function with groupby (no lambda key, using default key)
cpdef void cpdef_groupby():
    for _section, section_items in groupby(shoppers):
        for shopper in shoppers:
            print(shopper, section_items)  # B031
        print(shopper, section_items)  # B031

# Def method in cdef class with groupby
cdef class GroupbyClass:
    def groupby_method(self):
        for _section, section_items in groupby(shoppers, key=lambda p: p[0]):
            for shopper in shoppers:
                print(shopper, section_items)  # B031
            print(shopper, section_items)  # B031

