#---------------------------------------------------------------------------------
.SUFFIXES:
#---------------------------------------------------------------------------------
%:: %.cpp
%:: %.c
%:: %.s

ifeq ($(strip $(DEVKITARM)),)
$(error "Please set DEVKITARM in your environment. export DEVKITARM=/opt/devkitpro/devkitARM")
endif

include $(DEVKITARM)/3ds_rules

#---------------------------------------------------------------------------------
# TARGET is the name of the output
# BUILD is the directory where object files & intermediate files will be placed
# SOURCES is a list of directories containing source code
# DATA is a list of directories containing data files
# INCLUDES is a list of directories containing header files
#---------------------------------------------------------------------------------
TARGET		:=	open3ds-runtime
BUILD		:=	build
SOURCES		:=	source
DATA		:=	data
INCLUDES	:=	include

#---------------------------------------------------------------------------------
# options for code generation
#---------------------------------------------------------------------------------
ARCH		:=	-march=armv6k -mtune=mpcore -mfloat-abi=hard -mtp=soft

CFLAGS		:=	-g -Wall -O2 -mword-relocations \
			-fomit-frame-pointer -ffunction-sections \
			$(ARCH)

CFLAGS		+=	$(INCLUDE) -DARM11 -D_3DS

CXXFLAGS	:=	$(CFLAGS) -fno-rtti -fno-exceptions -std=gnu++17

ASFLAGS		:=	-g $(ARCH)
LDFLAGS		=	-specs=3dsx.specs -g $(ARCH) -Wl,-Map,$(notdir $*.map)

LIBS		:=	-lcitro2d -lcitro3d -lctru -lm

#---------------------------------------------------------------------------------
# list of directories containing libraries, this must be the top level containing
# include and lib
#---------------------------------------------------------------------------------
LIBDIRS		:=	$(PORTLIBS) $(DEVKITPRO)/libctru

#---------------------------------------------------------------------------------
# no real need to edit anything past this point unless you need to add additional
# rules for different file formats
#---------------------------------------------------------------------------------

#---------------------------------------------------------------------------------
# Any directories in which general user files are associated
# with the application
#---------------------------------------------------------------------------------

#---------------------------------------------------------------------------------
# List of directories containing header files
#---------------------------------------------------------------------------------
INCLUDE		:=	$(foreach dir,$(INCLUDES),-I$(curdir)/$(dir)) \
			$(foreach dir,$(LIBDIRS),-I$(dir)/include) \
			-I$(CURDIR)/$(BUILD)

#---------------------------------------------------------------------------------
# list of directories containing libraries
#---------------------------------------------------------------------------------
LIBPATHS	:=	$(foreach dir,$(LIBDIRS),-L$(dir)/lib)

#---------------------------------------------------------------------------------
# list of libraries to link, the order of libraries matters
#---------------------------------------------------------------------------------

#---------------------------------------------------------------------------------
# no real need to edit anything past this point unless you need to add additional
# rules for different file formats
#---------------------------------------------------------------------------------

#---------------------------------------------------------------------------------
# Any directories in which general user files are associated
# with the application
#---------------------------------------------------------------------------------

export OUTPUT	:=	$(CURDIR)/$(TARGET)
export TOPDIR	:=	$(CURDIR)

export VPATH	:=	$(foreach dir,$(SOURCES),$(CURDIR)/$(dir)) \
			$(foreach dir,$(DATA),$(CURDIR)/$(dir))

export DEPSDIR	:=	$(CURDIR)/$(BUILD)

#---------------------------------------------------------------------------------
# automatically build a list of object files for our project
#---------------------------------------------------------------------------------
CFILES		:=	$(foreach dir,$(SOURCES),$(notdir $(wildcard $(dir)/*.*)))
CFILES		:=	$(filter %.c,$(CFILES))

CPPFILES	:=	$(foreach dir,$(SOURCES),$(notdir $(wildcard $(dir)/*.*)))
CPPFILES	:=	$(filter %.cpp,$(CPPFILES))

SFILES		:=	$(foreach dir,$(SOURCES),$(notdir $(wildcard $(dir)/*.*)))
SFILES		:=	$(filter %.s,$(SFILES))

BINFILES	:=	$(foreach dir,$(DATA),$(notdir $(wildcard $(dir)/*.*)))

#---------------------------------------------------------------------------------
# use CXX for linking C++ projects
#---------------------------------------------------------------------------------
export LINK	:=	$(CXX)

#---------------------------------------------------------------------------------
# list of object files
#---------------------------------------------------------------------------------
OFILES		:=	$(addsuffix .o,$(BINFILES))
OFILES		+=	$(CPPFILES:.cpp=.o)
OFILES		+=	$(CFILES:.c=.o)
OFILES		+=	$(SFILES:.s=.o)

#---------------------------------------------------------------------------------
# list of include directories
#---------------------------------------------------------------------------------
export INCLUDE	:=	$(INCLUDE)

#---------------------------------------------------------------------------------
# target flags
#---------------------------------------------------------------------------------
export TGT_CFLAGS	:=	$(CFLAGS) -MMD -MP -MF $(DEPSDIR)/$*.d

export TGT_CXXFLAGS	:=	$(CXXFLAGS) -MMD -MP -MF $(DEPSDIR)/$*.d

export TGT_ASFLAGS	:=	$(ASFLAGS)

export TGT_LDFLAGS	:=	$(LDFLAGS)

export TGT_LIBPATHS	:=	$(LIBPATHS)

export TGT_LIBS	:=	$(LIBS)

export TGT_ARFLAGS	:=	-rus

#---------------------------------------------------------------------------------
# main targets
#---------------------------------------------------------------------------------

.PHONY: all clean

all: $(BUILD) $(OUTPUT).3dsx

$(BUILD):
	@[ -d $@ ] || mkdir -p $@

#---------------------------------------------------------------------------------
# you need a rule for each format you wish to support
#---------------------------------------------------------------------------------

#---------------------------------------------------------------------------------
# the executable rules
#---------------------------------------------------------------------------------

$(OUTPUT).elf	:=	$(OFILES)

#---------------------------------------------------------------------------------
# main targets
#---------------------------------------------------------------------------------

$(OUTPUT).3dsx	:	$(OUTPUT).elf

#---------------------------------------------------------------------------------
# this rule is used for assembling object files
#---------------------------------------------------------------------------------

-include $(DEPSDIR)/*.d

#---------------------------------------------------------------------------------
# dependencies
#---------------------------------------------------------------------------------

#---------------------------------------------------------------------------------
# clean target
#---------------------------------------------------------------------------------
clean:
	@echo clean ...
	@rm -fr $(BUILD) $(TARGET).elf $(TARGET).3dsx $(TARGET).cia

#---------------------------------------------------------------------------------
# run
#---------------------------------------------------------------------------------

run:

#---------------------------------------------------------------------------------
# these rules are used for assembling object files
#---------------------------------------------------------------------------------
