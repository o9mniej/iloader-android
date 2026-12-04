package dev.o9mniej.droidloader.usbhost

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.hardware.usb.UsbConstants
import android.hardware.usb.UsbDevice
import android.hardware.usb.UsbDeviceConnection
import android.hardware.usb.UsbManager
import android.os.Build
import androidx.core.content.ContextCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
internal class InspectDeviceArgs {
    lateinit var deviceName: String
}

@TauriPlugin
class UsbHostPlugin(private val activity: Activity) : Plugin(activity) {
    companion object {
        private const val ACTION_USB_PERMISSION =
            "dev.o9mniej.droidloader.USB_PERMISSION"
    }

    @Command
    fun listDevices(invoke: Invoke) {
        val manager = activity.getSystemService(Context.USB_SERVICE) as UsbManager
        val devices = JSArray()

        manager.deviceList.values.forEach { device ->
            val item = JSObject()
            item.put("deviceName", device.deviceName)
            item.put("vendorId", device.vendorId)
            item.put("productId", device.productId)
            item.put("deviceClass", device.deviceClass)
            item.put("deviceSubclass", device.deviceSubclass)
            item.put("deviceProtocol", device.deviceProtocol)
            item.put("manufacturerName", device.manufacturerName)
            item.put("productName", device.productName)
            devices.put(item)
        }

        val result = JSObject()
        result.put("devices", devices)
        invoke.resolve(result)
    }

    @Command
    fun inspectDevice(invoke: Invoke) {
        val args = invoke.parseArgs(InspectDeviceArgs::class.java)
        val manager = activity.getSystemService(Context.USB_SERVICE) as UsbManager
        val device = manager.deviceList[args.deviceName]

        if (device == null) {
            invoke.reject("USB device is no longer connected")
            return
        }

        if (manager.hasPermission(device)) {
            inspectAndResolve(manager, device, invoke)
            return
        }

        val filter = IntentFilter(ACTION_USB_PERMISSION)
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                if (intent.action != ACTION_USB_PERMISSION) return

                try {
                    val granted = intent.getBooleanExtra(
                        UsbManager.EXTRA_PERMISSION_GRANTED,
                        false
                    )
                    if (granted) {
                        inspectAndResolve(manager, device, invoke)
                    } else {
                        invoke.reject("USB permission was denied")
                    }
                } finally {
                    try {
                        activity.unregisterReceiver(this)
                    } catch (_: IllegalArgumentException) {
                        // Receiver was already unregistered.
                    }
                }
            }
        }

        ContextCompat.registerReceiver(
            activity,
            receiver,
            filter,
            ContextCompat.RECEIVER_NOT_EXPORTED
        )

        val permissionIntent = PendingIntent.getBroadcast(
            activity,
            device.deviceId,
            Intent(ACTION_USB_PERMISSION).setPackage(activity.packageName),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE
        )

        try {
            manager.requestPermission(device, permissionIntent)
        } catch (error: Exception) {
            activity.unregisterReceiver(receiver)
            invoke.reject("Could not request USB permission: ${error.message}")
        }
    }

    private fun inspectAndResolve(
        manager: UsbManager,
        device: UsbDevice,
        invoke: Invoke
    ) {
        val connection: UsbDeviceConnection? = manager.openDevice(device)
        if (connection == null) {
            invoke.reject("Android granted USB permission but could not open the device")
            return
        }

        try {
            val interfaces = JSArray()
            for (index in 0 until device.interfaceCount) {
                val usbInterface = device.getInterface(index)
                val item = JSObject()
                item.put("id", usbInterface.id)
                item.put("alternateSetting", usbInterface.alternateSetting)
                item.put("interfaceClass", usbInterface.interfaceClass)
                item.put("interfaceSubclass", usbInterface.interfaceSubclass)
                item.put("interfaceProtocol", usbInterface.interfaceProtocol)

                val endpoints = JSArray()
                for (endpointIndex in 0 until usbInterface.endpointCount) {
                    val endpoint = usbInterface.getEndpoint(endpointIndex)
                    val endpointItem = JSObject()
                    endpointItem.put("address", endpoint.address)
                    endpointItem.put(
                        "direction",
                        if (endpoint.direction == UsbConstants.USB_DIR_IN) "IN" else "OUT"
                    )
                    endpointItem.put("endpointType", endpointTypeName(endpoint.type))
                    endpointItem.put("attributes", endpoint.attributes)
                    endpointItem.put("maxPacketSize", endpoint.maxPacketSize)
                    endpointItem.put("interval", endpoint.interval)
                    endpoints.put(endpointItem)
                }

                item.put("endpoints", endpoints)
                interfaces.put(item)
            }

            val result = JSObject()
            result.put("deviceName", device.deviceName)
            result.put("permissionGranted", manager.hasPermission(device))
            result.put("connectionOpened", true)
            result.put("interfaceCount", device.interfaceCount)
            result.put("interfaces", interfaces)
            invoke.resolve(result)
        } catch (error: Exception) {
            invoke.reject("USB descriptor inspection failed: ${error.message}")
        } finally {
            connection.close()
        }
    }

    private fun endpointTypeName(type: Int): String = when (type) {
        UsbConstants.USB_ENDPOINT_XFER_CONTROL -> "CONTROL"
        UsbConstants.USB_ENDPOINT_XFER_ISOC -> "ISOCHRONOUS"
        UsbConstants.USB_ENDPOINT_XFER_BULK -> "BULK"
        UsbConstants.USB_ENDPOINT_XFER_INT -> "INTERRUPT"
        else -> "UNKNOWN"
    }
}
