package org.l2jmobius.commons.network.buffer;
/** Test stub: oversized backing array, so encrypt may grow the packet in place. */
public class WriteBuffer {
	public final byte[] a = new byte[4096]; public int lim;
	public WriteBuffer(byte[] init) { System.arraycopy(init, 0, a, 0, init.length); lim = init.length; }
	public byte readByte(int index) { return a[index]; }
	public void writeByte(int index, byte value) { a[index] = value; }
	public int limit() { return lim; }
	public void limit(int n) { lim = n; }
	public byte[] bytes() { return java.util.Arrays.copyOf(a, lim); }
}
