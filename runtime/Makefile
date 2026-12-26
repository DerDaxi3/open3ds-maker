ifeq ($(strip $(DEVKITARM)),)
$(error DEVKITARM ist nicht gesetzt)
endif
include $(DEVKITARM)/3ds_rules

ARCH     := -march=armv6k -mtune=mpcore -mfloat-abi=hard -mtp=soft
CXXFLAGS := -g -Wall -O2 -mword-relocations -ffunction-sections $(ARCH) -D__3DS__ \
            -fno-rtti -fno-exceptions -std=gnu++17 -I$(CTRULIB)/include
OBJ      := $(patsubst %.cpp,%.o,$(wildcard source/*.cpp))

.DEFAULT_GOAL := runtime.elf

runtime.elf: $(OBJ)
	$(CXX) -specs=3dsx.specs $(ARCH) $(OBJ) -L$(CTRULIB)/lib -lcitro2d -lcitro3d -lctru -lm -o $@

%.o: %.cpp
	$(CXX) $(CXXFLAGS) -c $< -o $@

clean:
	rm -f source/*.o runtime.elf
