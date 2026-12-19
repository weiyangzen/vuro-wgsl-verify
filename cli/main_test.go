package main

import (
	"strings"
	"testing"
)

func TestReceiptAndWasmControls(t *testing.T) {
	if err := VerifyWasmHeader([]byte{0x00, 'a', 's', 'm', 1, 0, 0, 0}); err != nil {
		t.Fatalf("valid wasm failed: %v", err)
	}
	if err := VerifyWasmHeader([]byte("bad")); err == nil {
		t.Fatalf("invalid wasm accepted")
	}
	good := MilestoneReceipt{MilestoneID: "M1", CommitSHA: strings.Repeat("f", 40), License: "Apache-2.0", PayloadSize: 1024}
	for i := 0; i < 1000000; i++ {
		r := good
		if i&1 == 1 {
			r.ClosedDep = true
			if ValidateReceipt(r) == 0 {
				t.Fatalf("closed dep accepted at %d", i)
			}
		} else if ValidateReceipt(r) != 0 {
			t.Fatalf("valid receipt rejected at %d", i)
		}
	}
}
