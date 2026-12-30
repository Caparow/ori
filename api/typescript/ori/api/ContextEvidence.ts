import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class ContextEvidence implements BaboonGeneratedLatest {
    private readonly _taskId: string;
    private readonly _eventId: string;
    private readonly _type: string;
    private readonly _recordedAt: string | undefined;
    private readonly _revision: bigint | undefined;
    private readonly _text: string | undefined;
    private readonly _evidence: string | undefined;
    private readonly _artifactName: string | undefined;
    private readonly _workingRevision: string | undefined;
    private readonly _lens: string | undefined;
    private readonly _revisionReviewed: string | undefined;
    private readonly _verdict: string | undefined;
    private readonly _truncated: boolean;

    constructor(taskId: string, eventId: string, type_: string, recordedAt: string | undefined, revision: bigint | undefined, text: string | undefined, evidence: string | undefined, artifactName: string | undefined, workingRevision: string | undefined, lens: string | undefined, revisionReviewed: string | undefined, verdict: string | undefined, truncated: boolean) {
        this._taskId = taskId
        this._eventId = eventId
        this._type = type_
        this._recordedAt = recordedAt
        this._revision = revision
        this._text = text
        this._evidence = evidence
        this._artifactName = artifactName
        this._workingRevision = workingRevision
        this._lens = lens
        this._revisionReviewed = revisionReviewed
        this._verdict = verdict
        this._truncated = truncated
    }

    public get taskId(): string {
        return this._taskId;
    }
    public get eventId(): string {
        return this._eventId;
    }
    public get type_(): string {
        return this._type;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }
    public get revision(): bigint | undefined {
        return this._revision;
    }
    public get text(): string | undefined {
        return this._text;
    }
    public get evidence(): string | undefined {
        return this._evidence;
    }
    public get artifactName(): string | undefined {
        return this._artifactName;
    }
    public get workingRevision(): string | undefined {
        return this._workingRevision;
    }
    public get lens(): string | undefined {
        return this._lens;
    }
    public get revisionReviewed(): string | undefined {
        return this._revisionReviewed;
    }
    public get verdict(): string | undefined {
        return this._verdict;
    }
    public get truncated(): boolean {
        return this._truncated;
    }

    public toJSON(): Record<string, unknown> {
        return {
            taskId: this._taskId,
            eventId: this._eventId,
            type: this._type,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined,
            revision: this._revision !== undefined ? this._revision : undefined,
            text: this._text !== undefined ? this._text : undefined,
            evidence: this._evidence !== undefined ? this._evidence : undefined,
            artifactName: this._artifactName !== undefined ? this._artifactName : undefined,
            workingRevision: this._workingRevision !== undefined ? this._workingRevision : undefined,
            lens: this._lens !== undefined ? this._lens : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            truncated: this._truncated
        };
    }

    public with(overrides: {taskId?: string; eventId?: string; type?: string; recordedAt?: string | undefined; revision?: bigint | undefined; text?: string | undefined; evidence?: string | undefined; artifactName?: string | undefined; workingRevision?: string | undefined; lens?: string | undefined; revisionReviewed?: string | undefined; verdict?: string | undefined; truncated?: boolean}): ContextEvidence {
        return new ContextEvidence(
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'eventId' in overrides ? overrides.eventId! : this._eventId,
            'type' in overrides ? overrides.type! : this._type,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt,
            'revision' in overrides ? overrides.revision! : this._revision,
            'text' in overrides ? overrides.text! : this._text,
            'evidence' in overrides ? overrides.evidence! : this._evidence,
            'artifactName' in overrides ? overrides.artifactName! : this._artifactName,
            'workingRevision' in overrides ? overrides.workingRevision! : this._workingRevision,
            'lens' in overrides ? overrides.lens! : this._lens,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'truncated' in overrides ? overrides.truncated! : this._truncated
        );
    }

    public static fromPlain(obj: {taskId: string; eventId: string; type: string; recordedAt: string | undefined; revision: bigint | undefined; text: string | undefined; evidence: string | undefined; artifactName: string | undefined; workingRevision: string | undefined; lens: string | undefined; revisionReviewed: string | undefined; verdict: string | undefined; truncated: boolean}): ContextEvidence {
        return new ContextEvidence(
            obj.taskId,
            obj.eventId,
            obj.type,
            obj.recordedAt,
            obj.revision,
            obj.text,
            obj.evidence,
            obj.artifactName,
            obj.workingRevision,
            obj.lens,
            obj.revisionReviewed,
            obj.verdict,
            obj.truncated
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextEvidence.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextEvidence.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextEvidence'
    public baboonTypeIdentifier() {
        return ContextEvidence.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ContextEvidence.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ContextEvidence.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ContextEvidence.BaboonMinReaderVersions
    }
    public static jsonCodec(): ContextEvidence_JsonCodec {
        return ContextEvidence_JsonCodec.instance
    }
    public static binCodec(): ContextEvidence_UEBACodec {
        return ContextEvidence_UEBACodec.instance
    }
}

export class ContextEvidence_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ContextEvidence): unknown {
        if (this !== ContextEvidence_JsonCodec.lazyInstance.value) {
          return ContextEvidence_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "taskId": value.taskId,
            "eventId": value.eventId,
            "type": value.type_,
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
            "revision": value.revision === undefined ? null : value.revision.toString(),
            "text": value.text === undefined ? null : value.text,
            "evidence": value.evidence === undefined ? null : value.evidence,
            "artifactName": value.artifactName === undefined ? null : value.artifactName,
            "workingRevision": value.workingRevision === undefined ? null : value.workingRevision,
            "lens": value.lens === undefined ? null : value.lens,
            "revisionReviewed": value.revisionReviewed === undefined ? null : value.revisionReviewed,
            "verdict": value.verdict === undefined ? null : value.verdict,
            "truncated": value.truncated,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ContextEvidence {
        if (this !== ContextEvidence_JsonCodec .lazyInstance.value) {
            return ContextEvidence_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ContextEvidence (
            obj["taskId"] as string,
            obj["eventId"] as string,
            obj["type"] as string,
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
            obj["revision"] === undefined || obj["revision"] === null ? undefined : obj["revision"] === undefined || obj["revision"] === null ? undefined : BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["text"] === undefined || obj["text"] === null ? undefined : obj["text"] === undefined || obj["text"] === null ? undefined : obj["text"] as string,
            obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] as string,
            obj["artifactName"] === undefined || obj["artifactName"] === null ? undefined : obj["artifactName"] === undefined || obj["artifactName"] === null ? undefined : obj["artifactName"] as string,
            obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] as string,
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] as string,
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] as string,
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] as string,
            obj["truncated"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextEvidence_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextEvidence_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextEvidence'
    public baboonTypeIdentifier() {
        return ContextEvidence_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextEvidence_JsonCodec())
    public static get instance(): ContextEvidence_JsonCodec {
        return ContextEvidence_JsonCodec.lazyInstance.value
    }
}

export class ContextEvidence_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ContextEvidence, writer: BaboonBinWriter): void {
        if (this !== ContextEvidence_UEBACodec.lazyInstance.value) {
            ContextEvidence_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.taskId);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.eventId);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.type_);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.recordedAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.recordedAt);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.revision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.revision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.text === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.text);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.evidence === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.evidence);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.artifactName === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.artifactName);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.workingRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.workingRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.lens === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.lens);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.revisionReviewed === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.revisionReviewed);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.verdict === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.verdict);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.truncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.taskId);
            BinTools.writeString(writer, value.eventId);
            BinTools.writeString(writer, value.type_);
            if (value.recordedAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.recordedAt);
            }
            if (value.revision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.revision);
            }
            if (value.text === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.text);
            }
            if (value.evidence === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.evidence);
            }
            if (value.artifactName === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.artifactName);
            }
            if (value.workingRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.workingRevision);
            }
            if (value.lens === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.lens);
            }
            if (value.revisionReviewed === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.revisionReviewed);
            }
            if (value.verdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.verdict);
            }
            BinTools.writeBool(writer, value.truncated);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextEvidence {
        if (this !== ContextEvidence_UEBACodec .lazyInstance.value) {
            return ContextEvidence_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 12);
        if (ctx.useIndices && indexCount !== 12) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const taskId = BinTools.readString(reader);
        const eventId = BinTools.readString(reader);
        const type_ = BinTools.readString(reader);
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const text = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const evidence = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifactName = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const workingRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const lens = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const truncated = BinTools.readBool(reader);
        return new ContextEvidence(
            taskId,
            eventId,
            type_,
            recordedAt,
            revision,
            text,
            evidence,
            artifactName,
            workingRevision,
            lens,
            revisionReviewed,
            verdict,
            truncated,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextEvidence_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextEvidence_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextEvidence'
    public baboonTypeIdentifier() {
        return ContextEvidence_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextEvidence_UEBACodec())
    public static get instance(): ContextEvidence_UEBACodec {
        return ContextEvidence_UEBACodec.lazyInstance.value
    }
}