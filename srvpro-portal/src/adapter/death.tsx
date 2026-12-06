// SRVPRO_PLUGIN_NAME srvpro::plugin::death
import { ClockCircleOutlined } from '@ant-design/icons'
import { App as AntdApp, Button, Tooltip } from 'antd'

export function Death({ room }: { room: string }) {
  const { message } = AntdApp.useApp()

  const start = async () => {
    try {
      const response = await srvpro_fetch(`/api/death?death=${encodeURIComponent(room)}`, { method: 'POST' })
      if (!response.ok) throw new Error(`无法开始死亡回合：${response.status}`)
      message.success('死亡回合已开始')
    } catch (failure) {
      message.error(failure instanceof Error ? failure.message : '无法开始死亡回合')
    }
  }

  return <Tooltip title="开始死亡回合"><Button type="text" icon={<ClockCircleOutlined />} onClick={start} /></Tooltip>
}
