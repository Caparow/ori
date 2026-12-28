import {In as artifactadd_In} from './artifactadd/in'
import {Out as artifactadd_Out} from './artifactadd/out'
import {In as artifactdelete_In} from './artifactdelete/in'
import {Out as artifactdelete_Out} from './artifactdelete/out'
import {In as artifactlink_In} from './artifactlink/in'
import {Out as artifactlink_Out} from './artifactlink/out'
import {In as artifactlist_In} from './artifactlist/in'
import {Out as artifactlist_Out} from './artifactlist/out'
import {In as artifactread_In} from './artifactread/in'
import {Out as artifactread_Out} from './artifactread/out'
import {In as artifactremove_In} from './artifactremove/in'
import {Out as artifactremove_Out} from './artifactremove/out'
import {In as artifactshow_In} from './artifactshow/in'
import {Out as artifactshow_Out} from './artifactshow/out'
import {In as artifactupdate_In} from './artifactupdate/in'
import {Out as artifactupdate_Out} from './artifactupdate/out'
import {In as artifactuploadbegin_In} from './artifactuploadbegin/in'
import {Out as artifactuploadbegin_Out} from './artifactuploadbegin/out'
import {In as artifactuploadchunk_In} from './artifactuploadchunk/in'
import {Out as artifactuploadchunk_Out} from './artifactuploadchunk/out'
import {In as artifactuploadfinish_In} from './artifactuploadfinish/in'
import {Out as artifactuploadfinish_Out} from './artifactuploadfinish/out'
import {In as artifactuploadstatus_In} from './artifactuploadstatus/in'
import {Out as artifactuploadstatus_Out} from './artifactuploadstatus/out'

export interface ArtifactService {
    artifactAdd(arg: artifactadd_In): Promise<artifactadd_Out>;
    artifactUploadBegin(arg: artifactuploadbegin_In): Promise<artifactuploadbegin_Out>;
    artifactUploadChunk(arg: artifactuploadchunk_In): Promise<artifactuploadchunk_Out>;
    artifactUploadStatus(arg: artifactuploadstatus_In): Promise<artifactuploadstatus_Out>;
    artifactUploadFinish(arg: artifactuploadfinish_In): Promise<artifactuploadfinish_Out>;
    artifactLink(arg: artifactlink_In): Promise<artifactlink_Out>;
    artifactUpdate(arg: artifactupdate_In): Promise<artifactupdate_Out>;
    artifactList(arg: artifactlist_In): Promise<artifactlist_Out>;
    artifactShow(arg: artifactshow_In): Promise<artifactshow_Out>;
    artifactRead(arg: artifactread_In): Promise<artifactread_Out>;
    artifactDelete(arg: artifactdelete_In): Promise<artifactdelete_Out>;
    artifactRemove(arg: artifactremove_In): Promise<artifactremove_Out>;
}